// Copyright (c) 2026 utkarshlakhera07
// Licensed under the GNU GPLv3 (see LICENSE).

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, State};
use url::Url;

use crate::modules::secrets::{self, SecretsState};

pub const BYOK_SERVICE: &str = "aerocode.byok";
const PROFILES_FILENAME: &str = "api-profiles.json";

const ENV_BLOCKLIST: &[&str] = &[
    "PATH",
    "LD_PRELOAD",
    "LD_LIBRARY_PATH",
    "DYLD_INSERT_LIBRARIES",
    "HOME",
    "USERPROFILE",
    "SHELL",
    "COMSPEC",
    "ZDOTDIR",
    "WSLENV",
];

static PROFILES_LOCK: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ApiProvider {
    #[serde(rename = "anthropic", alias = "Anthropic")]
    Anthropic,
    #[serde(rename = "openai", alias = "open_ai", alias = "OpenAi", alias = "OpenAI")]
    OpenAi,
    #[serde(rename = "gemini", alias = "Gemini")]
    Gemini,
    #[serde(
        rename = "openai_compatible",
        alias = "open_ai_compatible",
        alias = "OpenAiCompatible"
    )]
    OpenAiCompatible,
}

impl ApiProvider {
    pub fn default_endpoint(self) -> &'static str {
        match self {
            Self::Anthropic => "https://api.anthropic.com",
            Self::OpenAi | Self::OpenAiCompatible => "https://api.openai.com",
            Self::Gemini => "https://generativelanguage.googleapis.com",
        }
    }

    pub fn default_env_var(self) -> &'static str {
        match self {
            Self::Anthropic => "ANTHROPIC_API_KEY",
            Self::OpenAi | Self::OpenAiCompatible => "OPENAI_API_KEY",
            Self::Gemini => "GEMINI_API_KEY",
        }
    }

    pub fn default_model(self) -> &'static str {
        match self {
            Self::Anthropic => "claude-sonnet-4-20250514",
            Self::OpenAi => "gpt-4o",
            Self::Gemini => "gemini-2.5-flash",
            Self::OpenAiCompatible => "gpt-4o-mini",
        }
    }
}

/// Persisted profile metadata. NEVER stores raw API keys or secrets.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ApiProfileMeta {
    pub id: String,
    pub name: String,
    pub provider: ApiProvider,
    pub endpoint: String,
    pub model: String,
    #[serde(default)]
    pub env_var_override: Option<String>,
    #[serde(default)]
    pub inject_to_terminal: bool,
    #[serde(default)]
    pub is_active: bool,
    #[serde(default)]
    pub created_at_unix: u64,
    #[serde(default)]
    pub updated_at_unix: u64,
    #[serde(default)]
    pub request_count: u64,
    #[serde(default)]
    pub last_used_unix: Option<u64>,
}

/// Safe view returned to the frontend (contains masked preview only, never raw key).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiProfileView {
    pub id: String,
    pub name: String,
    pub provider: ApiProvider,
    pub endpoint: String,
    pub model: String,
    pub env_var_override: Option<String>,
    pub resolved_env_var: String,
    pub inject_to_terminal: bool,
    pub is_active: bool,
    pub has_key: bool,
    pub masked_key: Option<String>,
    pub created_at_unix: u64,
    pub updated_at_unix: u64,
    pub request_count: u64,
    pub last_used_unix: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiProfileInput {
    pub id: Option<String>,
    pub name: String,
    pub provider: ApiProvider,
    pub endpoint: Option<String>,
    pub model: String,
    pub api_key: Option<String>,
    #[serde(default)]
    pub clear_key: Option<bool>,
    #[serde(default)]
    pub env_var_override: Option<String>,
    #[serde(default)]
    pub inject_to_terminal: bool,
    #[serde(default)]
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiTestResult {
    pub ok: bool,
    pub status_code: Option<u16>,
    pub latency_ms: u64,
    pub message: String,
    pub model_checked: String,
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn mask_key(raw: &str) -> String {
    let trimmed = raw.trim();
    let chars: Vec<char> = trimmed.chars().collect();
    let len = chars.len();
    if len == 0 {
        return String::new();
    }
    if len <= 4 {
        return "••••".to_string();
    }
    if len <= 8 {
        let tail: String = chars[len - 2..].iter().collect();
        return format!("••••{tail}");
    }
    if len <= 14 {
        let head: String = chars[..2].iter().collect();
        let tail: String = chars[len - 4..].iter().collect();
        return format!("{head}••••{tail}");
    }
    let prefix_len = if trimmed.starts_with("sk-ant-") { 7 } else { 4 };
    let head: String = chars[..prefix_len].iter().collect();
    let tail: String = chars[len - 4..].iter().collect();
    format!("{head}••••{tail}")
}

/// Strictly validates `^[A-Z][A-Z0-9_]{1,63}$` and blocks security-sensitive env vars.
pub fn validate_env_var_name(name: &str) -> Result<(), String> {
    let bytes = name.as_bytes();
    if bytes.len() < 2 || bytes.len() > 64 {
        return Err(
            "Environment variable name must be 2 to 64 characters matching ^[A-Z][A-Z0-9_]{1,63}$."
                .to_string(),
        );
    }
    if !bytes[0].is_ascii_uppercase() {
        return Err(
            "Environment variable name must start with an uppercase ASCII letter [A-Z]."
                .to_string(),
        );
    }
    if !bytes[1..]
        .iter()
        .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || *b == b'_')
    {
        return Err(
            "Environment variable name may only contain uppercase letters, digits, and underscores."
                .to_string(),
        );
    }
    if ENV_BLOCKLIST.contains(&name) {
        return Err(format!(
            "Environment variable '{name}' is reserved/blocked for security reasons."
        ));
    }
    Ok(())
}

pub fn validate_endpoint_url(raw: &str) -> Result<Url, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Endpoint URL cannot be empty.".to_string());
    }
    let parsed = Url::parse(trimmed).map_err(|e| format!("Invalid endpoint URL: {e}"))?;
    match parsed.scheme() {
        "http" | "https" => {}
        other => {
            return Err(format!(
                "Unsupported endpoint scheme '{other}': only http:// and https:// are allowed."
            ));
        }
    }
    if parsed.host_str().is_none() {
        return Err("Endpoint URL must include a valid host.".to_string());
    }
    Ok(parsed)
}

fn profiles_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join(PROFILES_FILENAME))
}

pub(crate) fn load_profiles_from(path: &Path) -> Result<Vec<ApiProfileMeta>, String> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let bytes = fs::read(path).map_err(|e| format!("Failed to read {}: {e}", path.display()))?;
    if bytes.is_empty() {
        return Ok(Vec::new());
    }
    serde_json::from_slice::<Vec<ApiProfileMeta>>(&bytes)
        .map_err(|e| format!("Failed to parse {}: {e}", path.display()))
}

pub(crate) fn save_profiles_to(path: &Path, profiles: &[ApiProfileMeta]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let bytes = serde_json::to_vec_pretty(profiles).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, &bytes).map_err(|e| format!("Failed to write {}: {e}", tmp.display()))?;
    fs::rename(&tmp, path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!("Failed to replace {}: {e}", path.display())
    })?;
    Ok(())
}

pub(crate) fn load_profiles(app: &AppHandle) -> Result<Vec<ApiProfileMeta>, String> {
    let _guard = PROFILES_LOCK.lock().map_err(|e| e.to_string())?;
    let path = profiles_path(app)?;
    load_profiles_from(&path)
}

pub(crate) fn save_profiles(app: &AppHandle, profiles: &[ApiProfileMeta]) -> Result<(), String> {
    let _guard = PROFILES_LOCK.lock().map_err(|e| e.to_string())?;
    let path = profiles_path(app)?;
    save_profiles_to(&path, profiles)
}

pub(crate) fn record_profile_usage(app: &AppHandle, profile_id: &str) {
    let Ok(_guard) = PROFILES_LOCK.lock() else {
        return;
    };
    let Ok(path) = profiles_path(app) else {
        return;
    };
    let Ok(mut profiles) = load_profiles_from(&path) else {
        return;
    };
    if let Some(profile) = profiles.iter_mut().find(|p| p.id == profile_id) {
        profile.request_count = profile.request_count.saturating_add(1);
        profile.last_used_unix = Some(now_unix());
        let _ = save_profiles_to(&path, &profiles);
    }
}

pub(crate) async fn get_profile_key(
    app: &AppHandle,
    profile_id: &str,
) -> Result<Option<String>, String> {
    let Some(state) = app.try_state::<SecretsState>() else {
        return Err("SecretsState is not initialized.".to_string());
    };
    let val = secrets::secrets_get(
        app.clone(),
        state,
        BYOK_SERVICE.to_string(),
        profile_id.to_string(),
    )
    .await?;
    Ok(val.filter(|s| !s.trim().is_empty()))
}

async fn set_profile_key(app: &AppHandle, profile_id: &str, key: &str) -> Result<(), String> {
    let Some(state) = app.try_state::<SecretsState>() else {
        return Err("SecretsState is not initialized.".to_string());
    };
    secrets::secrets_set(
        app.clone(),
        state,
        BYOK_SERVICE.to_string(),
        profile_id.to_string(),
        key.to_string(),
    )
    .await
}

async fn delete_profile_key(app: &AppHandle, profile_id: &str) -> Result<(), String> {
    let Some(state) = app.try_state::<SecretsState>() else {
        return Err("SecretsState is not initialized.".to_string());
    };
    secrets::secrets_delete(
        app.clone(),
        state,
        BYOK_SERVICE.to_string(),
        profile_id.to_string(),
    )
    .await
}

fn get_profile_key_sync(
    app: &AppHandle,
    _secrets: &SecretsState,
    profile_id: &str,
) -> Result<Option<String>, String> {
    #[cfg(not(target_os = "linux"))]
    {
        let _ = app;
        let entry = keyring::Entry::new(BYOK_SERVICE, profile_id).map_err(|e| e.to_string())?;
        match entry.get_password() {
            Ok(v) if !v.trim().is_empty() => Ok(Some(v)),
            Ok(_) | Err(keyring::Error::NoEntry) => Ok(None),
            Err(err) => Err(err.to_string()),
        }
    }
    #[cfg(target_os = "linux")]
    {
        if let Some(state) = app.try_state::<SecretsState>() {
            return tauri::async_runtime::block_on(secrets::secrets_get(
                app.clone(),
                state,
                BYOK_SERVICE.to_string(),
                profile_id.to_string(),
            ))
            .map(|opt| opt.filter(|s| !s.trim().is_empty()));
        }
        let dir = app.path().app_local_data_dir().map_err(|e| e.to_string())?;
        let store = secrets::read_store_at(&dir.join("secrets.json"))?;
        let k = secrets::key(BYOK_SERVICE, profile_id);
        Ok(store.get(&k).filter(|s| !s.trim().is_empty()).cloned())
    }
}

fn resolved_env_var_name(profile: &ApiProfileMeta) -> String {
    if let Some(ref custom) = profile.env_var_override {
        let trimmed = custom.trim();
        if !trimmed.is_empty() && validate_env_var_name(trimmed).is_ok() {
            return trimmed.to_string();
        }
    }
    profile.provider.default_env_var().to_string()
}

fn to_view(meta: &ApiProfileMeta, key: Option<&str>) -> ApiProfileView {
    let trimmed_key = key.map(str::trim).filter(|k| !k.is_empty());
    ApiProfileView {
        id: meta.id.clone(),
        name: meta.name.clone(),
        provider: meta.provider,
        endpoint: meta.endpoint.clone(),
        model: meta.model.clone(),
        env_var_override: meta.env_var_override.clone(),
        resolved_env_var: resolved_env_var_name(meta),
        inject_to_terminal: meta.inject_to_terminal,
        is_active: meta.is_active,
        has_key: trimmed_key.is_some(),
        masked_key: trimmed_key.map(mask_key),
        created_at_unix: meta.created_at_unix,
        updated_at_unix: meta.updated_at_unix,
        request_count: meta.request_count,
        last_used_unix: meta.last_used_unix,
    }
}

fn generate_profile_id(name: &str, existing: &[ApiProfileMeta]) -> String {
    let slug: String = name
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    let base = if slug.is_empty() {
        "profile".to_string()
    } else {
        slug.chars().take(28).collect()
    };
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let mut candidate = format!("{base}-{:x}", ts & 0xffff_ffff);
    let mut idx = 1u32;
    while existing.iter().any(|p| p.id == candidate) {
        candidate = format!("{base}-{:x}-{idx}", ts & 0xffff_ffff);
        idx += 1;
    }
    candidate
}

pub fn resolve_terminal_env_vars_from_profiles<F>(
    profiles: &[ApiProfileMeta],
    get_key: F,
) -> Vec<(String, String)>
where
    F: Fn(&str) -> Option<String>,
{
    let mut ordered: Vec<&ApiProfileMeta> =
        profiles.iter().filter(|p| p.inject_to_terminal).collect();
    ordered.sort_by(|a, b| b.is_active.cmp(&a.is_active));

    let mut seen = HashSet::<String>::new();
    let mut out = Vec::<(String, String)>::new();

    for profile in ordered {
        let Some(key) = get_key(&profile.id).map(|s| s.trim().to_string()) else {
            continue;
        };
        if key.is_empty() {
            continue;
        }

        let primary_var = if let Some(ref ov) = profile.env_var_override {
            let trimmed = ov.trim();
            if trimmed.is_empty() {
                profile.provider.default_env_var().to_string()
            } else if validate_env_var_name(trimmed).is_ok() {
                trimmed.to_string()
            } else {
                log::warn!(
                    "skipping invalid env_var_override on profile '{}'",
                    profile.id
                );
                continue;
            }
        } else {
            profile.provider.default_env_var().to_string()
        };

        if seen.insert(primary_var.clone()) {
            out.push((primary_var, key));

            // Pair optional custom base URL only with the winning profile for that provider key
            let clean_endpoint = profile.endpoint.trim().trim_end_matches('/');
            if !clean_endpoint.is_empty() && validate_endpoint_url(clean_endpoint).is_ok() {
                match profile.provider {
                    ApiProvider::Anthropic
                        if clean_endpoint != ApiProvider::Anthropic.default_endpoint() =>
                    {
                        if seen.insert("ANTHROPIC_BASE_URL".to_string()) {
                            out.push(("ANTHROPIC_BASE_URL".to_string(), clean_endpoint.to_string()));
                        }
                    }
                    ApiProvider::OpenAi | ApiProvider::OpenAiCompatible
                        if clean_endpoint != ApiProvider::OpenAi.default_endpoint() =>
                    {
                        if seen.insert("OPENAI_BASE_URL".to_string()) {
                            out.push(("OPENAI_BASE_URL".to_string(), clean_endpoint.to_string()));
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    out
}

pub fn resolve_terminal_env_vars(
    app: &AppHandle,
    secrets: &SecretsState,
) -> Vec<(String, String)> {
    let profiles = match load_profiles(app) {
        Ok(p) => p,
        Err(e) => {
            log::warn!("failed to load api-profiles.json for terminal env: {e}");
            return Vec::new();
        }
    };
    resolve_terminal_env_vars_from_profiles(&profiles, |id| {
        get_profile_key_sync(app, secrets, id).ok().flatten()
    })
}

async fn build_views(app: &AppHandle, profiles: &[ApiProfileMeta]) -> Vec<ApiProfileView> {
    let mut views = Vec::with_capacity(profiles.len());
    for meta in profiles {
        let key = get_profile_key(app, &meta.id).await.ok().flatten();
        views.push(to_view(meta, key.as_deref()));
    }
    views
}

#[tauri::command]
pub async fn api_profiles_list(
    app: AppHandle,
    _secrets: State<'_, SecretsState>,
) -> Result<Vec<ApiProfileView>, String> {
    let profiles = load_profiles(&app)?;
    Ok(build_views(&app, &profiles).await)
}

#[tauri::command]
pub async fn api_profiles_upsert(
    app: AppHandle,
    _secrets: State<'_, SecretsState>,
    input: ApiProfileInput,
) -> Result<ApiProfileView, String> {
    let name = input.name.trim().to_string();
    if name.is_empty() {
        return Err("Profile name cannot be empty.".to_string());
    }
    let model = input.model.trim().to_string();
    let model = if model.is_empty() {
        input.provider.default_model().to_string()
    } else {
        model
    };

    let raw_endpoint = input.endpoint.unwrap_or_default();
    let endpoint = if raw_endpoint.trim().is_empty() {
        if input.provider == ApiProvider::OpenAiCompatible {
            return Err("Endpoint URL is required for OpenAI-Compatible providers.".to_string());
        }
        input.provider.default_endpoint().to_string()
    } else {
        let parsed = validate_endpoint_url(&raw_endpoint)?;
        parsed.as_str().trim_end_matches('/').to_string()
    };

    let env_var_override = match input.env_var_override {
        Some(ref ov) if !ov.trim().is_empty() => {
            let trimmed = ov.trim().to_string();
            validate_env_var_name(&trimmed)?;
            Some(trimmed)
        }
        _ => None,
    };

    let mut profiles = load_profiles(&app)?;
    let now = now_unix();

    let existing_idx = input
        .id
        .as_deref()
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .and_then(|id| profiles.iter().position(|p| p.id == id));

    let profile_id = match existing_idx {
        Some(idx) => profiles[idx].id.clone(),
        None => match input.id.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            Some(custom_id) => custom_id.to_string(),
            None => generate_profile_id(&name, &profiles),
        },
    };

    let become_active = input.is_active.unwrap_or(profiles.is_empty());
    if become_active {
        for p in &mut profiles {
            p.is_active = false;
        }
    }

    let updated_meta = if let Some(idx) = existing_idx {
        let p = &mut profiles[idx];
        p.name = name;
        p.provider = input.provider;
        p.endpoint = endpoint;
        p.model = model;
        p.env_var_override = env_var_override;
        p.inject_to_terminal = input.inject_to_terminal;
        if input.is_active.is_some() {
            p.is_active = become_active;
        }
        p.updated_at_unix = now;
        p.clone()
    } else {
        let meta = ApiProfileMeta {
            id: profile_id.clone(),
            name,
            provider: input.provider,
            endpoint,
            model,
            env_var_override,
            inject_to_terminal: input.inject_to_terminal,
            is_active: become_active,
            created_at_unix: now,
            updated_at_unix: now,
            request_count: 0,
            last_used_unix: None,
        };
        profiles.push(meta.clone());
        meta
    };

    if input.clear_key.unwrap_or(false) {
        delete_profile_key(&app, &profile_id).await?;
    } else if let Some(ref key) = input.api_key {
        let trimmed_key = key.trim();
        if !trimmed_key.is_empty() {
            set_profile_key(&app, &profile_id, trimmed_key).await?;
        }
    }

    save_profiles(&app, &profiles)?;
    let stored_key = get_profile_key(&app, &profile_id).await.ok().flatten();
    Ok(to_view(&updated_meta, stored_key.as_deref()))
}

#[tauri::command]
pub async fn api_profiles_delete(
    app: AppHandle,
    _secrets: State<'_, SecretsState>,
    id: String,
) -> Result<(), String> {
    let mut profiles = load_profiles(&app)?;
    let idx = profiles
        .iter()
        .position(|p| p.id == id)
        .ok_or_else(|| format!("API profile '{id}' not found."))?;
    let was_active = profiles[idx].is_active;
    profiles.remove(idx);
    if was_active {
        if let Some(first) = profiles.first_mut() {
            first.is_active = true;
        }
    }
    save_profiles(&app, &profiles)?;
    let _ = delete_profile_key(&app, &id).await;
    Ok(())
}

#[tauri::command]
pub async fn api_profiles_set_active(
    app: AppHandle,
    _secrets: State<'_, SecretsState>,
    id: String,
) -> Result<Vec<ApiProfileView>, String> {
    let mut profiles = load_profiles(&app)?;
    if !profiles.iter().any(|p| p.id == id) {
        return Err(format!("API profile '{id}' not found."));
    }
    let now = now_unix();
    for p in &mut profiles {
        p.is_active = p.id == id;
        if p.is_active {
            p.updated_at_unix = now;
        }
    }
    save_profiles(&app, &profiles)?;
    Ok(build_views(&app, &profiles).await)
}

#[tauri::command]
pub async fn api_profiles_test(
    app: AppHandle,
    _secrets: State<'_, SecretsState>,
    id: String,
) -> Result<ApiTestResult, String> {
    let profiles = load_profiles(&app)?;
    let profile = profiles
        .into_iter()
        .find(|p| p.id == id)
        .ok_or_else(|| format!("API profile '{id}' not found."))?;

    let api_key = match get_profile_key(&app, &profile.id).await? {
        Some(k) => k,
        None => {
            return Ok(ApiTestResult {
                ok: false,
                status_code: None,
                latency_ms: 0,
                message: "No API key stored in OS Keychain for this profile.".to_string(),
                model_checked: profile.model,
            });
        }
    };

    let parsed = validate_endpoint_url(&profile.endpoint)?;
    let base = parsed.as_str().trim_end_matches('/');

    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|e| format!("Failed to initialize HTTP client: {e}"))?;

    let started = Instant::now();
    let response = match profile.provider {
        ApiProvider::Anthropic => {
            let url = if base.ends_with("/v1") {
                format!("{base}/models")
            } else {
                format!("{base}/v1/models")
            };
            client
                .get(&url)
                .header("x-api-key", &api_key)
                .header("anthropic-version", "2023-06-01")
                .send()
                .await
        }
        ApiProvider::OpenAi | ApiProvider::OpenAiCompatible => {
            let models_url = if base.ends_with("/v1") {
                format!("{base}/models")
            } else {
                format!("{base}/v1/models")
            };
            let res = client
                .get(&models_url)
                .bearer_auth(&api_key)
                .send()
                .await;
            match res {
                Ok(r)
                    if r.status().as_u16() == 404 || r.status().as_u16() == 405 =>
                {
                    let chat_url = if base.ends_with("/v1") {
                        format!("{base}/chat/completions")
                    } else {
                        format!("{base}/v1/chat/completions")
                    };
                    client
                        .post(&chat_url)
                        .bearer_auth(&api_key)
                        .json(&serde_json::json!({
                            "model": profile.model,
                            "max_tokens": 1,
                            "messages": [{"role": "user", "content": "ping"}]
                        }))
                        .send()
                        .await
                }
                other => other,
            }
        }
        ApiProvider::Gemini => {
            let url = if base.ends_with("/v1beta") {
                format!("{base}/models")
            } else {
                format!("{base}/v1beta/models")
            };
            client
                .get(&url)
                .header("x-goog-api-key", &api_key)
                .send()
                .await
        }
    };

    let latency_ms = started.elapsed().as_millis() as u64;

    match response {
        Ok(res) => {
            let status = res.status();
            let code = status.as_u16();
            if status.is_success() {
                Ok(ApiTestResult {
                    ok: true,
                    status_code: Some(code),
                    latency_ms,
                    message: format!("Connection verified ({code} OK in {latency_ms} ms)."),
                    model_checked: profile.model,
                })
            } else {
                let err_snippet = res
                    .text()
                    .await
                    .unwrap_or_default()
                    .chars()
                    .take(240)
                    .collect::<String>();
                Ok(ApiTestResult {
                    ok: false,
                    status_code: Some(code),
                    latency_ms,
                    message: if err_snippet.is_empty() {
                        format!("Provider returned HTTP {code}.")
                    } else {
                        format!("HTTP {code}: {err_snippet}")
                    },
                    model_checked: profile.model,
                })
            }
        }
        Err(err) => Ok(ApiTestResult {
            ok: false,
            status_code: None,
            latency_ms,
            message: format!("Request failed: {err}"),
            model_checked: profile.model,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use tempfile::TempDir;

    fn sample_profile(
        id: &str,
        provider: ApiProvider,
        is_active: bool,
        inject_to_terminal: bool,
    ) -> ApiProfileMeta {
        ApiProfileMeta {
            id: id.to_string(),
            name: id.to_string(),
            provider,
            endpoint: provider.default_endpoint().to_string(),
            model: provider.default_model().to_string(),
            env_var_override: None,
            inject_to_terminal,
            is_active,
            created_at_unix: 1,
            updated_at_unix: 1,
            request_count: 0,
            last_used_unix: None,
        }
    }

    #[test]
    fn metadata_serialization_never_contains_secret_fields() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("api-profiles.json");
        let profiles = vec![sample_profile("claude-main", ApiProvider::Anthropic, true, true)];
        save_profiles_to(&path, &profiles).unwrap();

        let json = fs::read_to_string(&path).unwrap();
        assert!(!json.contains("api_key"));
        assert!(!json.contains("secret"));
        assert!(!json.contains("password"));
        assert!(!json.contains("sk-ant-"));

        let loaded = load_profiles_from(&path).unwrap();
        assert_eq!(loaded, profiles);
    }

    #[test]
    fn mask_key_handles_short_medium_and_long_keys_safely() {
        assert_eq!(mask_key(""), "");
        assert_eq!(mask_key("ab"), "••••");
        assert_eq!(mask_key("abcd"), "••••");
        assert_eq!(mask_key("abcdef"), "••••ef");
        assert_eq!(mask_key("12345678"), "••••78");
        assert_eq!(mask_key("sk-1234567890"), "sk••••7890");
        assert_eq!(
            mask_key("sk-ant-api03-abcdef1234569x2Q"),
            "sk-ant-••••9x2Q"
        );
        // Multi-byte UTF-8 safety: must not panic
        assert_eq!(mask_key("🔑🔐🗝️🔒🔓"), "••••🔒🔓");
    }

    #[test]
    fn validate_env_var_name_enforces_regex_and_blocklist() {
        assert!(validate_env_var_name("ANTHROPIC_API_KEY").is_ok());
        assert!(validate_env_var_name("OPENAI_API_KEY").is_ok());
        assert!(validate_env_var_name("GEMINI_API_KEY").is_ok());
        assert!(validate_env_var_name("MY_CUSTOM_KEY_2").is_ok());
        assert!(validate_env_var_name("AB").is_ok());

        // Regex failures
        assert!(validate_env_var_name("").is_err());
        assert!(validate_env_var_name("A").is_err());
        assert!(validate_env_var_name("1ABC").is_err());
        assert!(validate_env_var_name("_ABC").is_err());
        assert!(validate_env_var_name("lowercase_key").is_err());
        assert!(validate_env_var_name("BAD-KEY").is_err());
        assert!(validate_env_var_name("BAD=KEY").is_err());
        assert!(validate_env_var_name(&"A".repeat(65)).is_err());

        // Blocklist failures
        for blocked in [
            "PATH",
            "LD_PRELOAD",
            "LD_LIBRARY_PATH",
            "DYLD_INSERT_LIBRARIES",
            "HOME",
            "USERPROFILE",
            "SHELL",
            "COMSPEC",
            "ZDOTDIR",
            "WSLENV",
        ] {
            assert!(
                validate_env_var_name(blocked).is_err(),
                "expected {blocked} to be blocked"
            );
        }
    }

    #[test]
    fn terminal_env_resolution_prioritizes_active_and_deduplicates() {
        let mut p1 = sample_profile("inactive-openai", ApiProvider::OpenAi, false, true);
        p1.endpoint = "https://custom.proxy.local/v1".to_string();

        let p2 = sample_profile("active-openai", ApiProvider::OpenAi, true, true);
        let p3 = sample_profile("anthropic", ApiProvider::Anthropic, false, true);
        let p4 = sample_profile("disabled-gemini", ApiProvider::Gemini, false, false);
        let mut p5 = sample_profile("custom-override", ApiProvider::Gemini, false, true);
        p5.env_var_override = Some("MY_GEMINI_TOKEN".to_string());

        let mut keys = HashMap::new();
        keys.insert("inactive-openai", "sk-old".to_string());
        keys.insert("active-openai", "sk-active".to_string());
        keys.insert("anthropic", "sk-ant-123".to_string());
        keys.insert("disabled-gemini", "gem-off".to_string());
        keys.insert("custom-override", "gem-custom".to_string());

        let vars = resolve_terminal_env_vars_from_profiles(&[p1, p2, p3, p4, p5], |id| {
            keys.get(id).cloned()
        });

        assert_eq!(
            vars,
            vec![
                ("OPENAI_API_KEY".to_string(), "sk-active".to_string()),
                ("ANTHROPIC_API_KEY".to_string(), "sk-ant-123".to_string()),
                ("MY_GEMINI_TOKEN".to_string(), "gem-custom".to_string()),
            ]
        );
    }
}
