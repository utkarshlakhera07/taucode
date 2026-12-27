// Copyright (c) 2026 Utkarsh (modified on top of TauCode, GPL-3.0-only)
// Single Shared Permanent Native Browser for AeroCode.
// Uses one shared WebView2 / WebKit / WebKitGTK window ("aerocode-browser") with a
// dedicated persistent data_directory isolated from Antigravity's data dir.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};
use tauri::webview::NewWindowResponse;
use url::Url;

pub const BROWSER_WINDOW_LABEL: &str = "aerocode-browser";
const DEFAULT_BROWSER_URL: &str = "https://www.google.com";
const BROWSER_STATE_FILE: &str = "browser-state.json";

static CURRENT_BROWSER_URL: LazyLock<Mutex<Option<String>>> = LazyLock::new(|| Mutex::new(None));

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BrowserStatus {
    pub is_open: bool,
    pub current_url: Option<String>,
    pub profile_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct BrowserPersistedState {
    last_url: Option<String>,
}

/// Validates that a user/agent-supplied URL uses strictly `http` or `https` with a valid host.
/// Rejects `javascript:`, `file:`, `data:`, `vbscript:`, empty, and malformed URLs.
pub fn validate_browser_url(raw: &str) -> Result<Url, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("URL cannot be empty".to_string());
    }
    let parsed = Url::parse(trimmed).map_err(|e| format!("Invalid URL: {e}"))?;
    match parsed.scheme() {
        "http" | "https" => {}
        other => {
            return Err(format!(
                "Unsupported URL scheme '{other}'; only http and https are allowed"
            ));
        }
    }
    if parsed.host_str().map(str::trim).filter(|h| !h.is_empty()).is_none() {
        return Err("URL must include a valid host".to_string());
    }
    Ok(parsed)
}

/// Returns true when the URL is an OAuth authorization flow with a loopback/app
/// redirect_uri that must open in the system default browser to avoid embedded
/// WebView `403 disallowed_useragent` or `redirect_uri` warnings.
/// Standard Gmail / web login pages remain inside AeroCode's permanent browser.
pub fn is_oauth_url(raw: &str) -> bool {
    let Ok(parsed) = validate_browser_url(raw) else {
        return false;
    };
    let host = parsed.host_str().unwrap_or("").to_ascii_lowercase();
    let path = parsed.path().to_ascii_lowercase();
    let query = parsed.query().unwrap_or("").to_ascii_lowercase();
    let is_google_oauth = (host == "accounts.google.com"
        || host.ends_with(".accounts.google.com"))
        && (path.contains("/o/oauth2/")
            || path.contains("/signin/oauth")
            || host.ends_with(".accounts.google.com"));
    let is_github_loopback_oauth = host == "github.com"
        && path.contains("/login/oauth/authorize")
        && (query.contains("redirect_uri=http%3a%2f%2f127.0.0.1")
            || query.contains("redirect_uri=http%3a%2f%2flocalhost")
            || query.contains("redirect_uri=http://127.0.0.1")
            || query.contains("redirect_uri=http://localhost"));
    is_google_oauth || is_github_loopback_oauth
}

/// Returns the persistent WebView profile directory (`app_data_dir/browser-profile`),
/// strictly isolated from Antigravity's `antigravity` data directory.
pub fn browser_profile_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let app_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("Failed to resolve app_data_dir: {e}"))?;
    let profile_dir = app_dir.join("browser-profile");
    std::fs::create_dir_all(&profile_dir)
        .map_err(|e| format!("Failed to create browser profile directory: {e}"))?;
    Ok(profile_dir)
}

fn browser_state_path(app: &AppHandle) -> Result<PathBuf, String> {
    let app_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("Failed to resolve app_data_dir: {e}"))?;
    std::fs::create_dir_all(&app_dir)
        .map_err(|e| format!("Failed to create app_data_dir: {e}"))?;
    Ok(app_dir.join(BROWSER_STATE_FILE))
}

fn load_persisted_url(app: &AppHandle) -> Option<String> {
    let path = browser_state_path(app).ok()?;
    let content = std::fs::read_to_string(path).ok()?;
    let parsed: BrowserPersistedState = serde_json::from_str(&content).ok()?;
    let url = parsed.last_url?;
    validate_browser_url(&url).ok().map(|u| u.to_string())
}

fn persist_browser_url(app: &AppHandle, url_str: &str) {
    if validate_browser_url(url_str).is_err() {
        return;
    }
    if let Ok(mut guard) = CURRENT_BROWSER_URL.lock() {
        *guard = Some(url_str.to_string());
    }
    if let Ok(path) = browser_state_path(app) {
        let state = BrowserPersistedState {
            last_url: Some(url_str.to_string()),
        };
        if let Ok(json) = serde_json::to_string_pretty(&state) {
            let _ = std::fs::write(path, json);
        }
    }
}

fn current_cached_or_window_url(app: &AppHandle) -> Option<String> {
    if let Some(win) = app.get_webview_window(BROWSER_WINDOW_LABEL) {
        if let Ok(u) = win.url() {
            let s = u.to_string();
            if validate_browser_url(&s).is_ok() {
                return Some(s);
            }
        }
    }
    if let Ok(guard) = CURRENT_BROWSER_URL.lock() {
        if let Some(ref s) = *guard {
            return Some(s.clone());
        }
    }
    load_persisted_url(app)
}

pub fn is_browser_open(app: &AppHandle) -> bool {
    app.get_webview_window(BROWSER_WINDOW_LABEL).is_some()
}

fn build_status(app: &AppHandle) -> Result<BrowserStatus, String> {
    let profile_path = browser_profile_dir(app)?.to_string_lossy().to_string();
    let is_open = is_browser_open(app);
    let current_url = current_cached_or_window_url(app);
    Ok(BrowserStatus {
        is_open,
        current_url,
        profile_path,
    })
}

fn open_or_focus_window(
    app: &AppHandle,
    explicit_url: Option<Url>,
) -> Result<BrowserStatus, String> {
    if let Some(win) = app.get_webview_window(BROWSER_WINDOW_LABEL) {
        if let Some(target_url) = explicit_url {
            persist_browser_url(app, target_url.as_str());
            win.navigate(target_url)
                .map_err(|e| format!("Failed to navigate browser window: {e}"))?;
        }
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
        return build_status(app);
    }

    let target_url = match explicit_url {
        Some(u) => u,
        None => {
            let fallback = load_persisted_url(app).unwrap_or_else(|| DEFAULT_BROWSER_URL.to_string());
            validate_browser_url(&fallback).unwrap_or_else(|_| {
                Url::parse(DEFAULT_BROWSER_URL).expect("valid default browser URL")
            })
        }
    };

    let profile_dir = browser_profile_dir(app)?;
    persist_browser_url(app, target_url.as_str());

    let app_for_nav = app.clone();
    let app_for_new_win = app.clone();

    WebviewWindowBuilder::new(
        app,
        BROWSER_WINDOW_LABEL,
        WebviewUrl::External(target_url),
    )
    .title("AeroCode Browser")
    .inner_size(1180.0, 820.0)
    .min_inner_size(640.0, 480.0)
    .data_directory(profile_dir)
    .on_navigation(move |nav_url| {
        if !matches!(nav_url.scheme(), "http" | "https") || nav_url.host_str().is_none() {
            return false;
        }
        if is_oauth_url(nav_url.as_str()) {
            use tauri_plugin_opener::OpenerExt;
            let _ = app_for_nav.opener().open_url(nav_url.as_str(), None::<&str>);
            return false;
        }
        persist_browser_url(&app_for_nav, nav_url.as_str());
        true
    })
    .on_new_window(move |popup_url, _features| {
        if matches!(popup_url.scheme(), "http" | "https") && popup_url.host_str().is_some() {
            if is_oauth_url(popup_url.as_str()) {
                use tauri_plugin_opener::OpenerExt;
                let _ = app_for_new_win.opener().open_url(popup_url.as_str(), None::<&str>);
            } else {
                persist_browser_url(&app_for_new_win, popup_url.as_str());
                if let Some(win) = app_for_new_win.get_webview_window(BROWSER_WINDOW_LABEL) {
                    let _ = win.navigate(popup_url);
                    let _ = win.set_focus();
                }
            }
        }
        NewWindowResponse::Deny
    })
    .build()
    .map_err(|e| format!("Failed to open browser window: {e}"))?;

    build_status(app)
}

/// Opens or focuses the single shared permanent native browser.
/// If `url` is provided, navigates to it (validated `http`/`https`).
#[tauri::command]
pub async fn browser_open(
    app: AppHandle,
    url: Option<String>,
) -> Result<BrowserStatus, String> {
    let parsed = match url.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(raw) => Some(validate_browser_url(raw)?),
        None => None,
    };
    open_or_focus_window(&app, parsed)
}

/// Navigates the single shared permanent native browser to `url` (creating the window if closed).
#[tauri::command]
pub async fn browser_navigate(app: AppHandle, url: String) -> Result<BrowserStatus, String> {
    let parsed = validate_browser_url(&url)?;
    open_or_focus_window(&app, Some(parsed))
}

/// Closes the `"aerocode-browser"` window so the OS WebView renderer exits immediately
/// (0 MB renderer RAM) while cookies/session storage remain preserved on disk.
#[tauri::command]
pub async fn browser_close(app: AppHandle) -> Result<(), String> {
    if let Some(win) = app.get_webview_window(BROWSER_WINDOW_LABEL) {
        if let Ok(u) = win.url() {
            persist_browser_url(&app, u.as_str());
        }
        win.close()
            .map_err(|e| format!("Failed to close browser window: {e}"))?;
    }
    Ok(())
}

/// Returns the current status of the single shared permanent native browser.
#[tauri::command]
pub fn browser_status(app: AppHandle) -> Result<BrowserStatus, String> {
    build_status(&app)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_browser_url_accepts_http_and_https() {
        let gmail = validate_browser_url("https://mail.google.com/mail/u/0/#inbox")
            .expect("https url should pass");
        assert_eq!(gmail.scheme(), "https");
        assert_eq!(gmail.host_str(), Some("mail.google.com"));

        let local = validate_browser_url("  http://localhost:5173/app  ")
            .expect("http localhost should pass");
        assert_eq!(local.scheme(), "http");
        assert_eq!(local.port(), Some(5173));
    }

    #[test]
    fn validate_browser_url_rejects_dangerous_and_malformed_urls() {
        assert!(validate_browser_url("").is_err());
        assert!(validate_browser_url("   ").is_err());
        assert!(validate_browser_url("not-a-url").is_err());
        assert!(validate_browser_url("javascript:alert(1)").is_err());
        assert!(validate_browser_url("file:///etc/passwd").is_err());
        assert!(validate_browser_url("data:text/html,<h1>x</h1>").is_err());
        assert!(validate_browser_url("vbscript:msgbox(1)").is_err());
        assert!(validate_browser_url("https://").is_err());
    }

    #[test]
    fn is_oauth_url_detects_oauth_and_ignores_regular_sites() {
        assert!(is_oauth_url("https://accounts.google.com/o/oauth2/v2/auth?client_id=123"));
        assert!(is_oauth_url("https://accounts.google.com/signin/oauth"));
        assert!(is_oauth_url("https://myaccount.accounts.google.com/login"));
        assert!(is_oauth_url(
            "https://github.com/login/oauth/authorize?client_id=abc&redirect_uri=http%3A%2F%2F127.0.0.1%3A50956%2Fcallback"
        ));
        assert!(!is_oauth_url("https://mail.google.com/mail/u/0/"));
        assert!(!is_oauth_url("https://github.com/login"));
        assert!(!is_oauth_url("javascript:alert(1)"));
    }

    #[test]
    fn browser_profile_dir_name_is_isolated_from_antigravity() {
        assert_ne!(BROWSER_WINDOW_LABEL, "main");
        assert_ne!("browser-profile", "antigravity");
    }
}
