// Copyright (c) 2026 utkarshlakhera07
// Licensed under the GNU GPLv3 (see LICENSE).

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use tauri::ipc::Channel;
use tauri::{AppHandle, State};
use url::Url;

use crate::modules::api_profiles::{
    self, ApiProfileMeta, ApiProvider, validate_endpoint_url,
};
use crate::modules::secrets::SecretsState;

#[derive(Default)]
pub struct CustomChatState {
    cancellations: Mutex<HashMap<String, Arc<AtomicBool>>>,
}

impl CustomChatState {
    pub fn register(&self, request_id: &str) -> Arc<AtomicBool> {
        let flag = Arc::new(AtomicBool::new(false));
        if let Ok(mut guard) = self.cancellations.lock() {
            guard.insert(request_id.to_string(), Arc::clone(&flag));
        }
        flag
    }

    pub fn cancel(&self, request_id: &str) -> bool {
        if let Ok(guard) = self.cancellations.lock() {
            if let Some(flag) = guard.get(request_id) {
                flag.store(true, Ordering::Release);
                return true;
            }
        }
        false
    }

    pub fn remove(&self, request_id: &str) {
        if let Ok(mut guard) = self.cancellations.lock() {
            guard.remove(request_id);
        }
    }
}

struct RegistrationGuard<'a> {
    state: &'a CustomChatState,
    request_id: String,
}

impl Drop for RegistrationGuard<'_> {
    fn drop(&mut self) {
        self.state.remove(&self.request_id);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChatRole {
    System,
    User,
    Assistant,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: ChatRole,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomChatRequest {
    pub request_id: String,
    pub profile_id: Option<String>,
    pub model_override: Option<String>,
    pub system_prompt: Option<String>,
    pub messages: Vec<ChatMessage>,
    pub max_tokens: Option<u32>,
    pub temperature: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CustomChatEvent {
    Started {
        request_id: String,
        model: String,
        provider: ApiProvider,
    },
    Delta {
        request_id: String,
        text: String,
    },
    Done {
        request_id: String,
        full_text: String,
        cancelled: bool,
    },
    Error {
        request_id: String,
        message: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomChatResponse {
    pub request_id: String,
    pub content: String,
    pub model: String,
    pub cancelled: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BlockingChatRequest {
    pub profile_id: Option<String>,
    pub prompt: String,
    pub system_prompt: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BlockingChatResponse {
    pub ok: bool,
    pub content: String,
    pub model: String,
    pub error: Option<String>,
}

pub fn validate_chat_endpoint(endpoint: &str) -> Result<Url, String> {
    validate_endpoint_url(endpoint)
}

pub fn build_provider_url(
    provider: ApiProvider,
    endpoint: &str,
    model: &str,
    stream: bool,
) -> Result<String, String> {
    let parsed = validate_chat_endpoint(endpoint)?;
    let base = parsed.as_str().trim_end_matches('/');

    match provider {
        ApiProvider::Anthropic => {
            if base.ends_with("/v1/messages") {
                Ok(base.to_string())
            } else if base.ends_with("/v1") {
                Ok(format!("{base}/messages"))
            } else {
                Ok(format!("{base}/v1/messages"))
            }
        }
        ApiProvider::OpenAi | ApiProvider::OpenAiCompatible => {
            if base.ends_with("/chat/completions") {
                Ok(base.to_string())
            } else if base.ends_with("/v1") {
                Ok(format!("{base}/chat/completions"))
            } else {
                Ok(format!("{base}/v1/chat/completions"))
            }
        }
        ApiProvider::Gemini => {
            let clean_model = model.trim().strip_prefix("models/").unwrap_or(model.trim());
            if clean_model.is_empty()
                || clean_model.contains(['/', '\\', '?', '#', ' '])
                || clean_model.contains("..")
            {
                return Err("Invalid Gemini model name.".to_string());
            }
            let action = if stream {
                "streamGenerateContent?alt=sse"
            } else {
                "generateContent"
            };
            if base.ends_with("/v1beta") {
                Ok(format!("{base}/models/{clean_model}:{action}"))
            } else {
                Ok(format!("{base}/v1beta/models/{clean_model}:{action}"))
            }
        }
    }
}

fn build_http_client() -> Result<reqwest::Client, String> {
    // Only set connect_timeout; never set a short global .timeout(...) so long SSE streams never abort.
    reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(15))
        .build()
        .map_err(|e| format!("Failed to build HTTP client: {e}"))
}

fn resolve_target_profile(
    profiles: &[ApiProfileMeta],
    profile_id: Option<&str>,
) -> Result<ApiProfileMeta, String> {
    if let Some(id) = profile_id.map(str::trim).filter(|s| !s.is_empty()) {
        profiles
            .iter()
            .find(|p| p.id == id)
            .cloned()
            .ok_or_else(|| format!("API profile '{id}' not found."))
    } else {
        profiles
            .iter()
            .find(|p| p.is_active)
            .or_else(|| profiles.first())
            .cloned()
            .ok_or_else(|| {
                "No API profile configured. Add one in Settings → API Keys.".to_string()
            })
    }
}

fn build_request_body(
    provider: ApiProvider,
    model: &str,
    system_prompt: Option<&str>,
    messages: &[ChatMessage],
    max_tokens: Option<u32>,
    temperature: Option<f32>,
    stream: bool,
) -> serde_json::Value {
    let mut system_parts: Vec<String> = Vec::new();
    if let Some(sys) = system_prompt.map(str::trim).filter(|s| !s.is_empty()) {
        system_parts.push(sys.to_string());
    }
    for m in messages {
        if m.role == ChatRole::System && !m.content.trim().is_empty() {
            system_parts.push(m.content.trim().to_string());
        }
    }
    let combined_system = if system_parts.is_empty() {
        None
    } else {
        Some(system_parts.join("\n\n"))
    };

    let non_system: Vec<&ChatMessage> = messages
        .iter()
        .filter(|m| m.role != ChatRole::System)
        .collect();

    match provider {
        ApiProvider::Anthropic => {
            let api_messages: Vec<serde_json::Value> = non_system
                .iter()
                .map(|m| {
                    let role = match m.role {
                        ChatRole::Assistant => "assistant",
                        ChatRole::User | ChatRole::System => "user",
                    };
                    serde_json::json!({
                        "role": role,
                        "content": m.content,
                    })
                })
                .collect();
            let mut body = serde_json::json!({
                "model": model,
                "max_tokens": max_tokens.unwrap_or(4096),
                "stream": stream,
                "messages": api_messages,
            });
            if let Some(sys) = combined_system {
                body["system"] = serde_json::Value::String(sys);
            }
            if let Some(temp) = temperature {
                body["temperature"] = serde_json::json!(temp);
            }
            body
        }
        ApiProvider::OpenAi | ApiProvider::OpenAiCompatible => {
            let mut api_messages: Vec<serde_json::Value> = Vec::new();
            if let Some(sys) = combined_system {
                api_messages.push(serde_json::json!({
                    "role": "system",
                    "content": sys,
                }));
            }
            for m in non_system {
                let role = match m.role {
                    ChatRole::Assistant => "assistant",
                    ChatRole::System => "system",
                    ChatRole::User => "user",
                };
                api_messages.push(serde_json::json!({
                    "role": role,
                    "content": m.content,
                }));
            }
            let mut body = serde_json::json!({
                "model": model,
                "stream": stream,
                "messages": api_messages,
            });
            if let Some(mt) = max_tokens {
                body["max_tokens"] = serde_json::json!(mt);
            }
            if let Some(temp) = temperature {
                body["temperature"] = serde_json::json!(temp);
            }
            body
        }
        ApiProvider::Gemini => {
            let contents: Vec<serde_json::Value> = non_system
                .iter()
                .map(|m| {
                    let role = match m.role {
                        ChatRole::Assistant => "model",
                        ChatRole::User | ChatRole::System => "user",
                    };
                    serde_json::json!({
                        "role": role,
                        "parts": [{ "text": m.content }],
                    })
                })
                .collect();
            let mut body = serde_json::json!({
                "contents": contents,
            });
            if let Some(sys) = combined_system {
                body["systemInstruction"] = serde_json::json!({
                    "parts": [{ "text": sys }]
                });
            }
            let mut gen_cfg = serde_json::Map::new();
            if let Some(mt) = max_tokens {
                gen_cfg.insert("maxOutputTokens".to_string(), serde_json::json!(mt));
            }
            if let Some(temp) = temperature {
                gen_cfg.insert("temperature".to_string(), serde_json::json!(temp));
            }
            if !gen_cfg.is_empty() {
                body["generationConfig"] = serde_json::Value::Object(gen_cfg);
            }
            body
        }
    }
}

pub fn extract_sse_text(provider: ApiProvider, payload: &str) -> Result<Option<String>, String> {
    let val: serde_json::Value = match serde_json::from_str(payload) {
        Ok(v) => v,
        Err(_) => return Ok(None),
    };

    if let Some(err_msg) = val
        .get("error")
        .and_then(|e| e.get("message"))
        .and_then(|m| m.as_str())
    {
        return Err(err_msg.to_string());
    }

    match provider {
        ApiProvider::Anthropic => {
            if val.get("type").and_then(|t| t.as_str()) == Some("content_block_delta") {
                if let Some(text) = val
                    .get("delta")
                    .and_then(|d| d.get("text"))
                    .and_then(|t| t.as_str())
                {
                    if !text.is_empty() {
                        return Ok(Some(text.to_string()));
                    }
                }
            }
            Ok(None)
        }
        ApiProvider::OpenAi | ApiProvider::OpenAiCompatible => {
            if let Some(choices) = val.get("choices").and_then(|c| c.as_array()) {
                if let Some(first) = choices.first() {
                    if let Some(text) = first
                        .get("delta")
                        .and_then(|d| d.get("content"))
                        .and_then(|t| t.as_str())
                    {
                        if !text.is_empty() {
                            return Ok(Some(text.to_string()));
                        }
                    }
                    // Non-streaming fallback shape
                    if let Some(text) = first
                        .get("message")
                        .and_then(|m| m.get("content"))
                        .and_then(|t| t.as_str())
                    {
                        if !text.is_empty() {
                            return Ok(Some(text.to_string()));
                        }
                    }
                }
            }
            Ok(None)
        }
        ApiProvider::Gemini => {
            if let Some(parts) = val
                .get("candidates")
                .and_then(|c| c.as_array())
                .and_then(|arr| arr.first())
                .and_then(|cand| cand.get("content"))
                .and_then(|ct| ct.get("parts"))
                .and_then(|p| p.as_array())
            {
                let mut combined = String::new();
                for part in parts {
                    if let Some(text) = part.get("text").and_then(|t| t.as_str()) {
                        combined.push_str(text);
                    }
                }
                if !combined.is_empty() {
                    return Ok(Some(combined));
                }
            }
            Ok(None)
        }
    }
}

fn extract_non_stream_text(provider: ApiProvider, body_text: &str) -> Result<String, String> {
    let val: serde_json::Value =
        serde_json::from_str(body_text).map_err(|e| format!("Invalid JSON response: {e}"))?;
    if let Some(err_msg) = val
        .get("error")
        .and_then(|e| e.get("message"))
        .and_then(|m| m.as_str())
    {
        return Err(err_msg.to_string());
    }
    match provider {
        ApiProvider::Anthropic => {
            let mut out = String::new();
            if let Some(arr) = val.get("content").and_then(|c| c.as_array()) {
                for item in arr {
                    if let Some(t) = item.get("text").and_then(|v| v.as_str()) {
                        out.push_str(t);
                    }
                }
            }
            Ok(out)
        }
        ApiProvider::OpenAi | ApiProvider::OpenAiCompatible => Ok(val
            .get("choices")
            .and_then(|c| c.as_array())
            .and_then(|arr| arr.first())
            .and_then(|f| f.get("message"))
            .and_then(|m| m.get("content"))
            .and_then(|t| t.as_str())
            .unwrap_or_default()
            .to_string()),
        ApiProvider::Gemini => {
            let mut out = String::new();
            if let Some(parts) = val
                .get("candidates")
                .and_then(|c| c.as_array())
                .and_then(|arr| arr.first())
                .and_then(|cand| cand.get("content"))
                .and_then(|ct| ct.get("parts"))
                .and_then(|p| p.as_array())
            {
                for part in parts {
                    if let Some(t) = part.get("text").and_then(|v| v.as_str()) {
                        out.push_str(t);
                    }
                }
            }
            Ok(out)
        }
    }
}

async fn execute_streaming_chat<F>(
    app: &AppHandle,
    profile: &ApiProfileMeta,
    api_key: &str,
    model: &str,
    system_prompt: Option<&str>,
    messages: &[ChatMessage],
    max_tokens: Option<u32>,
    temperature: Option<f32>,
    cancel_flag: &AtomicBool,
    mut on_delta: F,
) -> Result<(String, bool), String>
where
    F: FnMut(&str),
{
    let url = build_provider_url(profile.provider, &profile.endpoint, model, true)?;
    let client = build_http_client()?;
    let body = build_request_body(
        profile.provider,
        model,
        system_prompt,
        messages,
        max_tokens,
        temperature,
        true,
    );

    let req = match profile.provider {
        ApiProvider::Anthropic => client
            .post(&url)
            .header("x-api-key", api_key)
            .header("anthropic-version", "2023-06-01")
            .header("content-type", "application/json")
            .json(&body),
        ApiProvider::OpenAi | ApiProvider::OpenAiCompatible => client
            .post(&url)
            .bearer_auth(api_key)
            .header("content-type", "application/json")
            .json(&body),
        ApiProvider::Gemini => client
            .post(&url)
            .header("x-goog-api-key", api_key)
            .header("content-type", "application/json")
            .json(&body),
    };

    let response = req
        .send()
        .await
        .map_err(|e| format!("Network request failed: {e}"))?;

    api_profiles::record_profile_usage(app, &profile.id);

    let status = response.status();
    if !status.is_success() {
        let code = status.as_u16();
        let err_body = response
            .text()
            .await
            .unwrap_or_default()
            .chars()
            .take(400)
            .collect::<String>();
        return Err(if err_body.is_empty() {
            format!("Provider returned HTTP {code}.")
        } else {
            format!("Provider returned HTTP {code}: {err_body}")
        });
    }

    let content_type = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_ascii_lowercase();

    // Handle providers/proxies that reply with plain JSON even when stream=true
    if content_type.contains("application/json") {
        let raw = response
            .text()
            .await
            .map_err(|e| format!("Failed to read response body: {e}"))?;
        let text = extract_non_stream_text(profile.provider, &raw)?;
        if !text.is_empty() {
            on_delta(&text);
        }
        return Ok((text, cancel_flag.load(Ordering::Acquire)));
    }

    let mut full_text = String::new();
    let mut line_buf: Vec<u8> = Vec::with_capacity(4096);
    let mut stream = response.bytes_stream();
    let mut cancelled = false;

    while let Some(chunk_res) = stream.next().await {
        if cancel_flag.load(Ordering::Acquire) {
            cancelled = true;
            break;
        }
        let chunk = chunk_res.map_err(|e| format!("Stream read error: {e}"))?;
        line_buf.extend_from_slice(&chunk);

        while let Some(nl_pos) = line_buf.iter().position(|&b| b == b'\n') {
            let raw_line = line_buf.drain(..=nl_pos).collect::<Vec<u8>>();
            if cancel_flag.load(Ordering::Acquire) {
                cancelled = true;
                break;
            }
            let line_str = String::from_utf8_lossy(&raw_line);
            let line = line_str.trim_end_matches(['\r', '\n']).trim();
            if line.is_empty() || line.starts_with(':') || line.starts_with("event:") {
                continue;
            }
            if let Some(data_part) = line.strip_prefix("data:") {
                let data = data_part.trim();
                if data == "[DONE]" {
                    return Ok((full_text, false));
                }
                if let Some(delta) = extract_sse_text(profile.provider, data)? {
                    full_text.push_str(&delta);
                    on_delta(&delta);
                }
            }
        }
        if cancelled {
            break;
        }
    }

    if !cancelled && !line_buf.is_empty() {
        let line_str = String::from_utf8_lossy(&line_buf);
        let line = line_str.trim();
        if let Some(data_part) = line.strip_prefix("data:") {
            let data = data_part.trim();
            if data != "[DONE]" {
                if let Some(delta) = extract_sse_text(profile.provider, data)? {
                    full_text.push_str(&delta);
                    on_delta(&delta);
                }
            }
        }
    }

    Ok((full_text, cancelled))
}

#[tauri::command]
pub async fn custom_chat_send(
    app: AppHandle,
    _secrets: State<'_, SecretsState>,
    state: State<'_, CustomChatState>,
    request: CustomChatRequest,
    on_chunk: Channel<CustomChatEvent>,
) -> Result<CustomChatResponse, String> {
    if request.request_id.trim().is_empty() {
        return Err("request_id cannot be empty.".to_string());
    }
    if request.messages.is_empty() {
        return Err("messages cannot be empty.".to_string());
    }

    let profiles = api_profiles::load_profiles(&app)?;
    let profile = resolve_target_profile(&profiles, request.profile_id.as_deref())?;
    let model = request
        .model_override
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&profile.model)
        .to_string();

    let api_key = api_profiles::get_profile_key(&app, &profile.id)
        .await?
        .ok_or_else(|| {
            format!(
                "No API key stored in OS Keychain for profile '{}'.",
                profile.name
            )
        })?;

    let cancel_flag = state.register(&request.request_id);
    let _guard = RegistrationGuard {
        state: &state,
        request_id: request.request_id.clone(),
    };

    let _ = on_chunk.send(CustomChatEvent::Started {
        request_id: request.request_id.clone(),
        model: model.clone(),
        provider: profile.provider,
    });

    let req_id_for_delta = request.request_id.clone();
    let result = execute_streaming_chat(
        &app,
        &profile,
        &api_key,
        &model,
        request.system_prompt.as_deref(),
        &request.messages,
        request.max_tokens,
        request.temperature,
        &cancel_flag,
        |delta| {
            let _ = on_chunk.send(CustomChatEvent::Delta {
                request_id: req_id_for_delta.clone(),
                text: delta.to_string(),
            });
        },
    )
    .await;

    match result {
        Ok((full_text, cancelled)) => {
            let _ = on_chunk.send(CustomChatEvent::Done {
                request_id: request.request_id.clone(),
                full_text: full_text.clone(),
                cancelled,
            });
            Ok(CustomChatResponse {
                request_id: request.request_id,
                content: full_text,
                model,
                cancelled,
            })
        }
        Err(err) => {
            let _ = on_chunk.send(CustomChatEvent::Error {
                request_id: request.request_id.clone(),
                message: err.clone(),
            });
            Err(err)
        }
    }
}

#[tauri::command]
pub fn custom_chat_cancel(
    state: State<'_, CustomChatState>,
    request_id: String,
) -> Result<(), String> {
    state.cancel(&request_id);
    Ok(())
}

pub async fn run_chat_blocking(
    app: &tauri::AppHandle,
    _secrets: &crate::modules::secrets::SecretsState,
    request: BlockingChatRequest,
) -> BlockingChatResponse {
    if request.prompt.trim().is_empty() {
        return BlockingChatResponse {
            ok: false,
            content: String::new(),
            model: String::new(),
            error: Some("Prompt cannot be empty.".to_string()),
        };
    }

    let profiles = match api_profiles::load_profiles(app) {
        Ok(p) => p,
        Err(e) => {
            return BlockingChatResponse {
                ok: false,
                content: String::new(),
                model: String::new(),
                error: Some(e),
            };
        }
    };

    let profile = match resolve_target_profile(&profiles, request.profile_id.as_deref()) {
        Ok(p) => p,
        Err(e) => {
            return BlockingChatResponse {
                ok: false,
                content: String::new(),
                model: String::new(),
                error: Some(e),
            };
        }
    };

    let api_key = match api_profiles::get_profile_key(app, &profile.id).await {
        Ok(Some(k)) => k,
        Ok(None) => {
            return BlockingChatResponse {
                ok: false,
                content: String::new(),
                model: profile.model,
                error: Some(format!(
                    "No API key stored in OS Keychain for profile '{}'.",
                    profile.name
                )),
            };
        }
        Err(e) => {
            return BlockingChatResponse {
                ok: false,
                content: String::new(),
                model: profile.model,
                error: Some(e),
            };
        }
    };

    let model = profile.model.clone();
    let messages = vec![ChatMessage {
        role: ChatRole::User,
        content: request.prompt,
    }];
    let never_cancel = AtomicBool::new(false);

    match execute_streaming_chat(
        app,
        &profile,
        &api_key,
        &model,
        request.system_prompt.as_deref(),
        &messages,
        None,
        None,
        &never_cancel,
        |_| {},
    )
    .await
    {
        Ok((content, _)) => BlockingChatResponse {
            ok: true,
            content,
            model,
            error: None,
        },
        Err(err) => BlockingChatResponse {
            ok: false,
            content: String::new(),
            model,
            error: Some(err),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_http_and_https_endpoints_only() {
        assert!(validate_chat_endpoint("https://api.anthropic.com").is_ok());
        assert!(validate_chat_endpoint("http://127.0.0.1:11434/v1").is_ok());

        assert!(validate_chat_endpoint("").is_err());
        assert!(validate_chat_endpoint("file:///etc/passwd").is_err());
        assert!(validate_chat_endpoint("javascript:alert(1)").is_err());
        assert!(validate_chat_endpoint("data:text/plain,hello").is_err());
        assert!(validate_chat_endpoint("ftp://example.com").is_err());
    }

    #[test]
    fn builds_provider_urls_cleanly() {
        assert_eq!(
            build_provider_url(
                ApiProvider::Anthropic,
                "https://api.anthropic.com",
                "claude-sonnet-4-20250514",
                true
            )
            .unwrap(),
            "https://api.anthropic.com/v1/messages"
        );
        assert_eq!(
            build_provider_url(
                ApiProvider::OpenAi,
                "https://api.openai.com/",
                "gpt-4o",
                true
            )
            .unwrap(),
            "https://api.openai.com/v1/chat/completions"
        );
        assert_eq!(
            build_provider_url(
                ApiProvider::OpenAiCompatible,
                "http://127.0.0.1:11434/v1",
                "llama3.2",
                true
            )
            .unwrap(),
            "http://127.0.0.1:11434/v1/chat/completions"
        );
        assert_eq!(
            build_provider_url(
                ApiProvider::Gemini,
                "https://generativelanguage.googleapis.com",
                "gemini-2.5-flash",
                true
            )
            .unwrap(),
            "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash:streamGenerateContent?alt=sse"
        );
        assert!(build_provider_url(
            ApiProvider::Gemini,
            "https://generativelanguage.googleapis.com",
            "bad/model?key=leak",
            true
        )
        .is_err());
    }

    #[test]
    fn cancellation_flag_toggles_and_cleans_up() {
        let state = CustomChatState::default();
        let flag = state.register("req-42");
        assert!(!flag.load(Ordering::Acquire));

        assert!(state.cancel("req-42"));
        assert!(flag.load(Ordering::Acquire));
        assert!(!state.cancel("nonexistent"));

        state.remove("req-42");
        assert!(!state.cancel("req-42"));
    }

    #[test]
    fn extracts_sse_text_for_all_providers() {
        let ant = r#"{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"Hello"}}"#;
        assert_eq!(
            extract_sse_text(ApiProvider::Anthropic, ant).unwrap(),
            Some("Hello".to_string())
        );

        let oai = r#"{"choices":[{"delta":{"content":"World"}}]}"#;
        assert_eq!(
            extract_sse_text(ApiProvider::OpenAi, oai).unwrap(),
            Some("World".to_string())
        );

        let gem = r#"{"candidates":[{"content":{"parts":[{"text":"Gem"}]}}]}"#;
        assert_eq!(
            extract_sse_text(ApiProvider::Gemini, gem).unwrap(),
            Some("Gem".to_string())
        );

        let err = r#"{"error":{"message":"Invalid API key"}}"#;
        assert_eq!(
            extract_sse_text(ApiProvider::OpenAi, err).unwrap_err(),
            "Invalid API key"
        );
    }
}
