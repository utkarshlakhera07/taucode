// Copyright (c) 2026 utkarshlakhera07 (modified on top of TauCode, GPL-3.0-only)
// Desktop Remote Companion Bridge over local HTTP with OS Keychain Bearer auth
// and strict WorkspaceRegistry path containment.

use crate::modules::antigravity::{
    request_frontend_eval, stop_antigravity_backend, BackendProcess,
};
use crate::modules::custom_chat::{run_chat_blocking, BlockingChatRequest};
use crate::modules::fs::to_canon;
use crate::modules::runtime_stats::collect_runtime_stats;
use crate::modules::secrets::{secrets_get, secrets_set, SecretsState};
use crate::modules::workspace::{resolve_launch_dir, WorkspaceRegistry};
use serde::{Deserialize, Serialize};
use std::io::{ErrorKind, Read, Write};
use std::net::{TcpListener, TcpStream, UdpSocket};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Manager, State};

pub const DEFAULT_COMPANION_PORT: u16 = 8787;
const KEYCHAIN_SERVICE: &str = "aerocode.companion";
const KEYCHAIN_ACCOUNT: &str = "pairing_token";
const MAX_HTTP_BODY_BYTES: usize = 1_048_576; // 1 MiB
const MAX_FILE_READ_BYTES: u64 = 1_048_576; // 1 MiB
const MAX_WORKSPACE_ENTRIES: usize = 500;

struct CompanionInner {
    running: Arc<AtomicBool>,
    allow_lan: bool,
    port: u16,
    token: Arc<Mutex<Option<String>>>,
    worker: Option<std::thread::JoinHandle<()>>,
}

pub struct CompanionState {
    inner: Mutex<CompanionInner>,
}

impl CompanionState {
    pub fn stop_sync(&self) {
        let worker = if let Ok(mut guard) = self.inner.lock() {
            guard.running.store(false, Ordering::Release);
            guard.worker.take()
        } else {
            None
        };
        if let Some(handle) = worker {
            let _ = handle.join();
        }
    }
}

impl Default for CompanionState {
    fn default() -> Self {
        Self {
            inner: Mutex::new(CompanionInner {
                running: Arc::new(AtomicBool::new(false)),
                allow_lan: false,
                port: DEFAULT_COMPANION_PORT,
                token: Arc::new(Mutex::new(None)),
                worker: None,
            }),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct CompanionStatus {
    pub running: bool,
    pub allow_lan: bool,
    pub port: u16,
    pub bind_address: String,
    pub host_ip: String,
    pub has_token: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct WorkspaceEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size: u64,
}

#[derive(Debug, Deserialize)]
struct ChatHttpBody {
    profile_id: Option<String>,
    prompt: String,
    system_prompt: Option<String>,
}

pub fn is_companion_running(app: &AppHandle) -> bool {
    let Some(state) = app.try_state::<CompanionState>() else {
        return false;
    };
    state
        .inner
        .lock()
        .map(|g| g.running.load(Ordering::Acquire))
        .unwrap_or(false)
}

/// Constant-time comparison of two byte slices to prevent timing side-channels
/// on Bearer token verification.
pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    let len_eq = a.len() == b.len();
    let max_len = a.len().max(b.len());
    let mut diff: u8 = if len_eq { 0 } else { 1 };
    for i in 0..max_len {
        let x = if i < a.len() { a[i] } else { 0 };
        let y = if i < b.len() { b[i] } else { 0 };
        diff |= x ^ y;
    }
    diff == 0 && len_eq
}

fn generate_pairing_token() -> Result<String, String> {
    let mut bytes = [0u8; 32];
    getrandom::getrandom(&mut bytes)
        .map_err(|e| format!("Failed to generate random pairing token: {e}"))?;
    let mut hex = String::with_capacity(64);
    for b in bytes {
        use std::fmt::Write as _;
        let _ = write!(hex, "{:02x}", b);
    }
    Ok(hex)
}

async fn ensure_pairing_token(
    app: &AppHandle,
    state: &CompanionState,
    secrets: State<'_, SecretsState>,
) -> Result<String, String> {
    {
        let guard = state
            .inner
            .lock()
            .map_err(|_| "Companion state mutex poisoned".to_string())?;
        if let Ok(tok_guard) = guard.token.lock() {
            if let Some(ref existing) = *tok_guard {
                if !existing.is_empty() {
                    return Ok(existing.clone());
                }
            }
        };
    }

    if let Some(stored) = secrets_get(
        app.clone(),
        secrets.clone(),
        KEYCHAIN_SERVICE.to_string(),
        KEYCHAIN_ACCOUNT.to_string(),
    )
    .await?
    {
        if !stored.trim().is_empty() {
            let trimmed = stored.trim().to_string();
            if let Ok(guard) = state.inner.lock() {
                if let Ok(mut tok_guard) = guard.token.lock() {
                    *tok_guard = Some(trimmed.clone());
                }
            }
            return Ok(trimmed);
        }
    }

    let fresh = generate_pairing_token()?;
    secrets_set(
        app.clone(),
        secrets,
        KEYCHAIN_SERVICE.to_string(),
        KEYCHAIN_ACCOUNT.to_string(),
        fresh.clone(),
    )
    .await?;

    if let Ok(guard) = state.inner.lock() {
        if let Ok(mut tok_guard) = guard.token.lock() {
            *tok_guard = Some(fresh.clone());
        }
    }
    Ok(fresh)
}

fn detect_host_ip(allow_lan: bool) -> String {
    if !allow_lan {
        return "127.0.0.1".to_string();
    }
    if let Ok(sock) = UdpSocket::bind("0.0.0.0:0") {
        if sock.connect("1.1.1.1:80").is_ok() {
            if let Ok(local) = sock.local_addr() {
                let ip = local.ip().to_string();
                if !ip.starts_with("0.") {
                    return ip;
                }
            }
        }
    }
    "127.0.0.1".to_string()
}

fn build_status(inner: &CompanionInner) -> CompanionStatus {
    let running = inner.running.load(Ordering::Acquire);
    let has_token = inner
        .token
        .lock()
        .map(|g| g.as_ref().is_some_and(|s| !s.is_empty()))
        .unwrap_or(false);
    let bind_host = if inner.allow_lan {
        "0.0.0.0"
    } else {
        "127.0.0.1"
    };
    CompanionStatus {
        running,
        allow_lan: inner.allow_lan,
        port: inner.port,
        bind_address: format!("{}:{}", bind_host, inner.port),
        host_ip: detect_host_ip(inner.allow_lan),
        has_token,
    }
}

#[tauri::command]
pub async fn companion_status(
    app: AppHandle,
    state: State<'_, CompanionState>,
    secrets: State<'_, SecretsState>,
) -> Result<CompanionStatus, String> {
    let has_cached = state
        .inner
        .lock()
        .map(|g| {
            g.token
                .lock()
                .map(|t| t.as_ref().is_some_and(|s| !s.is_empty()))
                .unwrap_or(false)
        })
        .unwrap_or(false);

    if !has_cached {
        if let Ok(Some(stored)) = secrets_get(
            app,
            secrets,
            KEYCHAIN_SERVICE.to_string(),
            KEYCHAIN_ACCOUNT.to_string(),
        )
        .await
        {
            if !stored.trim().is_empty() {
                if let Ok(guard) = state.inner.lock() {
                    if let Ok(mut tok_guard) = guard.token.lock() {
                        *tok_guard = Some(stored.trim().to_string());
                    }
                }
            }
        }
    }

    let guard = state
        .inner
        .lock()
        .map_err(|_| "Companion state mutex poisoned".to_string())?;
    Ok(build_status(&guard))
}

#[tauri::command]
pub async fn companion_start(
    app: AppHandle,
    state: State<'_, CompanionState>,
    secrets: State<'_, SecretsState>,
    allow_lan: Option<bool>,
    port: Option<u16>,
) -> Result<CompanionStatus, String> {
    let _ = ensure_pairing_token(&app, &state, secrets).await?;

    let mut guard = state
        .inner
        .lock()
        .map_err(|_| "Companion state mutex poisoned".to_string())?;

    let next_lan = allow_lan.unwrap_or(guard.allow_lan);
    let next_port = port.unwrap_or(guard.port);

    if guard.running.load(Ordering::Acquire) {
        if guard.allow_lan == next_lan && guard.port == next_port {
            return Ok(build_status(&guard));
        }
        // Stop existing listener before rebinding with updated host/port.
        guard.running.store(false, Ordering::Release);
        if let Some(handle) = guard.worker.take() {
            let _ = handle.join();
        }
    }

    guard.allow_lan = next_lan;
    guard.port = next_port;

    let bind_addr = if next_lan {
        format!("0.0.0.0:{}", next_port)
    } else {
        format!("127.0.0.1:{}", next_port)
    };

    let listener = TcpListener::bind(&bind_addr)
        .map_err(|e| format!("Failed to bind companion server on {bind_addr}: {e}"))?;
    listener
        .set_nonblocking(true)
        .map_err(|e| format!("Failed to configure non-blocking listener: {e}"))?;

    let running_flag = Arc::new(AtomicBool::new(true));
    guard.running = running_flag.clone();
    let token_ref = guard.token.clone();
    let app_handle = app.clone();

    let handle = std::thread::spawn(move || {
        while running_flag.load(Ordering::Acquire) {
            match listener.accept() {
                Ok((stream, _addr)) => {
                    let app_c = app_handle.clone();
                    let tok_c = token_ref.clone();
                    std::thread::spawn(move || {
                        let _ = handle_connection(stream, app_c, tok_c);
                    });
                }
                Err(ref e) if e.kind() == ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(50));
                }
                Err(e) => {
                    log::warn!("Companion listener accept error: {e}");
                    std::thread::sleep(Duration::from_millis(100));
                }
            }
        }
    });

    guard.worker = Some(handle);
    Ok(build_status(&guard))
}

#[tauri::command]
pub async fn companion_stop(
    state: State<'_, CompanionState>,
) -> Result<CompanionStatus, String> {
    let worker = {
        let mut guard = state
            .inner
            .lock()
            .map_err(|_| "Companion state mutex poisoned".to_string())?;
        guard.running.store(false, Ordering::Release);
        guard.worker.take()
    };

    if let Some(handle) = worker {
        let _ = tauri::async_runtime::spawn_blocking(move || {
            let _ = handle.join();
        })
        .await;
    }

    let guard = state
        .inner
        .lock()
        .map_err(|_| "Companion state mutex poisoned".to_string())?;
    Ok(build_status(&guard))
}

#[tauri::command]
pub async fn companion_regenerate_token(
    app: AppHandle,
    state: State<'_, CompanionState>,
    secrets: State<'_, SecretsState>,
) -> Result<CompanionStatus, String> {
    let fresh = generate_pairing_token()?;
    secrets_set(
        app,
        secrets,
        KEYCHAIN_SERVICE.to_string(),
        KEYCHAIN_ACCOUNT.to_string(),
        fresh.clone(),
    )
    .await?;

    let guard = state
        .inner
        .lock()
        .map_err(|_| "Companion state mutex poisoned".to_string())?;
    if let Ok(mut tok_guard) = guard.token.lock() {
        *tok_guard = Some(fresh);
    }
    Ok(build_status(&guard))
}

#[tauri::command]
pub async fn companion_get_pairing_uri(
    app: AppHandle,
    state: State<'_, CompanionState>,
    secrets: State<'_, SecretsState>,
) -> Result<String, String> {
    let token = ensure_pairing_token(&app, &state, secrets).await?;
    let (host, port) = {
        let guard = state
            .inner
            .lock()
            .map_err(|_| "Companion state mutex poisoned".to_string())?;
        (detect_host_ip(guard.allow_lan), guard.port)
    };
    Ok(format!("aerocode://pair?host={host}&port={port}&token={token}"))
}

// ---------------------------------------------------------------------------
// Path Authorization & Containment
// ---------------------------------------------------------------------------

#[derive(Debug, PartialEq, Eq)]
enum PathAccessError {
    Forbidden(String),
    NotFound(String),
}

fn contains_parent_traversal(raw: &str) -> bool {
    Path::new(raw)
        .components()
        .any(|c| matches!(c, Component::ParentDir))
}

fn resolve_authorized_path(
    registry: &WorkspaceRegistry,
    raw_path: &str,
) -> Result<PathBuf, PathAccessError> {
    let trimmed = raw_path.trim();
    if trimmed.is_empty() || contains_parent_traversal(trimmed) {
        return Err(PathAccessError::Forbidden(
            "Path traversal or empty path is forbidden".to_string(),
        ));
    }
    let canon = std::fs::canonicalize(trimmed)
        .map_err(|e| PathAccessError::NotFound(format!("Path not found: {e}")))?;
    if !registry.is_authorized(&canon) {
        return Err(PathAccessError::Forbidden(
            "Path is outside authorized workspace".to_string(),
        ));
    }
    Ok(canon)
}

// ---------------------------------------------------------------------------
// HTTP Request Parsing, Bearer Auth & Routing
// ---------------------------------------------------------------------------

struct ParsedRequest {
    method: String,
    path: String,
    query: String,
    auth_header: Option<String>,
    body: Vec<u8>,
}

fn read_http_request(stream: &mut TcpStream) -> Result<ParsedRequest, String> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));

    let mut buf = Vec::with_capacity(4096);
    let mut temp = [0u8; 2048];
    let header_end;

    loop {
        let n = stream
            .read(&mut temp)
            .map_err(|e| format!("Read error: {e}"))?;
        if n == 0 {
            return Err("Empty request".to_string());
        }
        buf.extend_from_slice(&temp[..n]);
        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            header_end = pos;
            break;
        }
        if buf.len() > 64 * 1024 {
            return Err("HTTP headers too large".to_string());
        }
    }

    let header_text = String::from_utf8_lossy(&buf[..header_end]);
    let mut lines = header_text.lines();
    let request_line = lines.next().ok_or("Missing request line")?;
    let mut parts = request_line.split_whitespace();
    let method = parts.next().ok_or("Missing method")?.to_uppercase();
    let target = parts.next().ok_or("Missing target")?;

    let (path, query) = match target.split_once('?') {
        Some((p, q)) => (p.to_string(), q.to_string()),
        None => (target.to_string(), String::new()),
    };

    let mut auth_header: Option<String> = None;
    let mut content_length: usize = 0;

    for line in lines {
        if let Some((name, val)) = line.split_once(':') {
            let name_lower = name.trim().to_ascii_lowercase();
            if name_lower == "authorization" {
                auth_header = Some(val.trim().to_string());
            } else if name_lower == "content-length" {
                content_length = val.trim().parse::<usize>().unwrap_or(0);
            }
        }
    }

    if content_length > MAX_HTTP_BODY_BYTES {
        return Err("Request body too large".to_string());
    }

    let mut body = buf[header_end + 4..].to_vec();
    while body.len() < content_length {
        let remaining = content_length - body.len();
        let to_read = remaining.min(temp.len());
        let n = stream
            .read(&mut temp[..to_read])
            .map_err(|e| format!("Body read error: {e}"))?;
        if n == 0 {
            break;
        }
        body.extend_from_slice(&temp[..n]);
    }
    body.truncate(content_length);

    Ok(ParsedRequest {
        method,
        path,
        query,
        auth_header,
        body,
    })
}

fn verify_bearer_auth(auth_header: Option<&str>, expected_token: Option<&str>) -> bool {
    let Some(expected) = expected_token.filter(|s| !s.is_empty()) else {
        return false;
    };
    let Some(header) = auth_header else {
        return false;
    };
    let Some((scheme, token)) = header.trim().split_once(' ') else {
        return false;
    };
    if !scheme.eq_ignore_ascii_case("bearer") {
        return false;
    }
    constant_time_eq(token.trim().as_bytes(), expected.as_bytes())
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
        } else if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (
                (bytes[i + 1] as char).to_digit(16),
                (bytes[i + 2] as char).to_digit(16),
            ) {
                out.push(((hi << 4) | lo) as u8);
                i += 3;
                continue;
            }
            out.push(bytes[i]);
            i += 1;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn query_param(query: &str, key: &str) -> Option<String> {
    for pair in query.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        if percent_decode(k) == key {
            return Some(percent_decode(v));
        }
    }
    None
}

fn send_json(
    stream: &mut TcpStream,
    status_code: u16,
    status_text: &str,
    payload: &serde_json::Value,
) -> std::io::Result<()> {
    let body = serde_json::to_string(payload).unwrap_or_else(|_| "{}".to_string());
    let header = format!(
        "HTTP/1.1 {status_code} {status_text}\r\n\
         Content-Type: application/json; charset=utf-8\r\n\
         Content-Length: {}\r\n\
         Access-Control-Allow-Origin: *\r\n\
         Access-Control-Allow-Methods: GET, POST, OPTIONS\r\n\
         Access-Control-Allow-Headers: Content-Type, Authorization\r\n\
         Connection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(header.as_bytes())?;
    stream.write_all(body.as_bytes())?;
    stream.flush()
}

fn handle_connection(
    mut stream: TcpStream,
    app: AppHandle,
    token_ref: Arc<Mutex<Option<String>>>,
) -> std::io::Result<()> {
    let req = match read_http_request(&mut stream) {
        Ok(r) => r,
        Err(e) => {
            return send_json(
                &mut stream,
                400,
                "Bad Request",
                &serde_json::json!({ "ok": false, "error": e }),
            );
        }
    };

    if req.method == "OPTIONS" {
        let resp = b"HTTP/1.1 204 No Content\r\n\
                     Access-Control-Allow-Origin: *\r\n\
                     Access-Control-Allow-Methods: GET, POST, OPTIONS\r\n\
                     Access-Control-Allow-Headers: Content-Type, Authorization\r\n\
                     Connection: close\r\n\r\n";
        stream.write_all(resp)?;
        return stream.flush();
    }

    let expected_token = token_ref.lock().ok().and_then(|g| g.clone());
    if !verify_bearer_auth(req.auth_header.as_deref(), expected_token.as_deref()) {
        return send_json(
            &mut stream,
            401,
            "Unauthorized",
            &serde_json::json!({ "ok": false, "error": "Unauthorized" }),
        );
    }

    match (req.method.as_str(), req.path.as_str()) {
        ("GET", "/api/v1/ping") => {
            let port = app
                .try_state::<CompanionState>()
                .and_then(|s| s.inner.lock().ok().map(|g| g.port))
                .unwrap_or(DEFAULT_COMPANION_PORT);
            send_json(
                &mut stream,
                200,
                "OK",
                &serde_json::json!({
                    "ok": true,
                    "app": "AeroCode",
                    "version": env!("CARGO_PKG_VERSION"),
                    "port": port,
                }),
            )
        }

        ("GET", "/api/v1/stats") => {
            match tauri::async_runtime::block_on(collect_runtime_stats(&app)) {
                Ok(stats) => send_json(
                    &mut stream,
                    200,
                    "OK",
                    &serde_json::json!({ "ok": true, "stats": stats }),
                ),
                Err(e) => send_json(
                    &mut stream,
                    500,
                    "Internal Server Error",
                    &serde_json::json!({ "ok": false, "error": e }),
                ),
            }
        }

        ("GET", "/api/v1/workspace") => {
            let registry = app.state::<WorkspaceRegistry>();
            let requested = query_param(&req.query, "path").filter(|s| !s.trim().is_empty());

            let target_dir = if let Some(raw) = requested {
                match resolve_authorized_path(&registry, &raw) {
                    Ok(p) => p,
                    Err(PathAccessError::Forbidden(msg)) => {
                        return send_json(
                            &mut stream,
                            403,
                            "Forbidden",
                            &serde_json::json!({ "ok": false, "error": msg }),
                        );
                    }
                    Err(PathAccessError::NotFound(msg)) => {
                        return send_json(
                            &mut stream,
                            404,
                            "Not Found",
                            &serde_json::json!({ "ok": false, "error": msg }),
                        );
                    }
                }
            } else {
                let active_ws = app
                    .try_state::<BackendProcess>()
                    .and_then(|b| b.0.lock().ok().and_then(|g| g.current_workspace.clone()));
                let candidate = active_ws
                    .map(PathBuf::from)
                    .unwrap_or_else(resolve_launch_dir);
                match std::fs::canonicalize(&candidate) {
                    Ok(canon) if registry.is_authorized(&canon) => canon,
                    Ok(_) => {
                        return send_json(
                            &mut stream,
                            403,
                            "Forbidden",
                            &serde_json::json!({ "ok": false, "error": "Workspace path is not authorized" }),
                        );
                    }
                    Err(e) => {
                        return send_json(
                            &mut stream,
                            404,
                            "Not Found",
                            &serde_json::json!({ "ok": false, "error": format!("Workspace not found: {e}") }),
                        );
                    }
                }
            };

            if !target_dir.is_dir() {
                return send_json(
                    &mut stream,
                    400,
                    "Bad Request",
                    &serde_json::json!({ "ok": false, "error": "Target path is not a directory" }),
                );
            }

            let mut entries = Vec::new();
            let read_dir = match std::fs::read_dir(&target_dir) {
                Ok(rd) => rd,
                Err(e) => {
                    return send_json(
                        &mut stream,
                        500,
                        "Internal Server Error",
                        &serde_json::json!({ "ok": false, "error": format!("Failed to read directory: {e}") }),
                    );
                }
            };

            for entry in read_dir.flatten() {
                if entries.len() >= MAX_WORKSPACE_ENTRIES {
                    break;
                }
                let Ok(ft) = entry.file_type() else {
                    continue;
                };
                if ft.is_symlink() {
                    continue;
                }
                let name = entry.file_name().to_string_lossy().to_string();
                let is_dir = ft.is_dir();
                let size = if is_dir {
                    0
                } else {
                    entry.metadata().map(|m| m.len()).unwrap_or(0)
                };
                entries.push(WorkspaceEntry {
                    name,
                    path: to_canon(entry.path()),
                    is_dir,
                    size,
                });
            }

            entries.sort_by(|a, b| {
                b.is_dir
                    .cmp(&a.is_dir)
                    .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            });

            send_json(
                &mut stream,
                200,
                "OK",
                &serde_json::json!({
                    "ok": true,
                    "root": to_canon(&target_dir),
                    "entries": entries,
                }),
            )
        }

        ("GET", "/api/v1/file") => {
            let Some(raw_path) = query_param(&req.query, "path").filter(|s| !s.trim().is_empty())
            else {
                return send_json(
                    &mut stream,
                    400,
                    "Bad Request",
                    &serde_json::json!({ "ok": false, "error": "Missing path query parameter" }),
                );
            };

            let registry = app.state::<WorkspaceRegistry>();
            let canon = match resolve_authorized_path(&registry, &raw_path) {
                Ok(p) => p,
                Err(PathAccessError::Forbidden(msg)) => {
                    return send_json(
                        &mut stream,
                        403,
                        "Forbidden",
                        &serde_json::json!({ "ok": false, "error": msg }),
                    );
                }
                Err(PathAccessError::NotFound(msg)) => {
                    return send_json(
                        &mut stream,
                        404,
                        "Not Found",
                        &serde_json::json!({ "ok": false, "error": msg }),
                    );
                }
            };

            if !canon.is_file() {
                return send_json(
                    &mut stream,
                    400,
                    "Bad Request",
                    &serde_json::json!({ "ok": false, "error": "Target is not a regular file" }),
                );
            }

            let meta = match std::fs::metadata(&canon) {
                Ok(m) => m,
                Err(e) => {
                    return send_json(
                        &mut stream,
                        500,
                        "Internal Server Error",
                        &serde_json::json!({ "ok": false, "error": e.to_string() }),
                    );
                }
            };

            let total_size = meta.len();
            let truncated = total_size > MAX_FILE_READ_BYTES;
            let file = match std::fs::File::open(&canon) {
                Ok(f) => f,
                Err(e) => {
                    return send_json(
                        &mut stream,
                        500,
                        "Internal Server Error",
                        &serde_json::json!({ "ok": false, "error": e.to_string() }),
                    );
                }
            };
            let mut raw_bytes = Vec::new();
            if let Err(e) = file.take(MAX_FILE_READ_BYTES).read_to_end(&mut raw_bytes) {
                return send_json(
                    &mut stream,
                    500,
                    "Internal Server Error",
                    &serde_json::json!({ "ok": false, "error": e.to_string() }),
                );
            }
            let sniff_len = raw_bytes.len().min(8192);
            if raw_bytes[..sniff_len].contains(&0) {
                return send_json(
                    &mut stream,
                    415,
                    "Unsupported Media Type",
                    &serde_json::json!({ "ok": false, "error": "Binary files are not supported" }),
                );
            }
            let content = String::from_utf8_lossy(&raw_bytes).into_owned();

            send_json(
                &mut stream,
                200,
                "OK",
                &serde_json::json!({
                    "ok": true,
                    "path": to_canon(&canon),
                    "content": content,
                    "size": total_size,
                    "truncated": truncated,
                }),
            )
        }

        ("GET", "/api/v1/terminals") => {
            match request_frontend_eval(&app, "list_tabs", serde_json::json!({}), Duration::from_secs(4)) {
                Ok(val) => {
                    let terminals: Vec<serde_json::Value> = val
                        .get("tabs")
                        .and_then(|t| t.as_array())
                        .map(|arr| {
                            arr.iter()
                                .filter(|tab| tab.get("kind").and_then(|k| k.as_str()) == Some("terminal"))
                                .cloned()
                                .collect()
                        })
                        .unwrap_or_default();
                    send_json(
                        &mut stream,
                        200,
                        "OK",
                        &serde_json::json!({ "ok": true, "terminals": terminals }),
                    )
                }
                Err(e) => send_json(
                    &mut stream,
                    504,
                    "Gateway Timeout",
                    &serde_json::json!({ "ok": false, "error": e }),
                ),
            }
        }

        ("GET", "/api/v1/terminals/output") => {
            let mut params = serde_json::Map::new();
            if let Some(tab_id) = query_param(&req.query, "tabId").and_then(|v| v.parse::<i64>().ok()) {
                params.insert("tabId".to_string(), serde_json::json!(tab_id));
            }
            if let Some(lines) = query_param(&req.query, "lines").and_then(|v| v.parse::<i64>().ok()) {
                params.insert("lines".to_string(), serde_json::json!(lines));
            }
            match request_frontend_eval(
                &app,
                "terminal_output",
                serde_json::Value::Object(params),
                Duration::from_secs(4),
            ) {
                Ok(res) => send_json(&mut stream, 200, "OK", &res),
                Err(e) => send_json(
                    &mut stream,
                    504,
                    "Gateway Timeout",
                    &serde_json::json!({ "ok": false, "error": e }),
                ),
            }
        }

        ("POST", "/api/v1/terminals/input") => {
            let params: serde_json::Value = match serde_json::from_slice(&req.body) {
                Ok(v) => v,
                Err(e) => {
                    return send_json(
                        &mut stream,
                        400,
                        "Bad Request",
                        &serde_json::json!({ "ok": false, "error": format!("Invalid JSON body: {e}") }),
                    );
                }
            };
            match request_frontend_eval(&app, "terminal_input", params, Duration::from_secs(4)) {
                Ok(res) => send_json(&mut stream, 200, "OK", &res),
                Err(e) => send_json(
                    &mut stream,
                    504,
                    "Gateway Timeout",
                    &serde_json::json!({ "ok": false, "error": e }),
                ),
            }
        }

        ("POST", "/api/v1/chat") => {
            let chat_body: ChatHttpBody = match serde_json::from_slice(&req.body) {
                Ok(v) => v,
                Err(e) => {
                    return send_json(
                        &mut stream,
                        400,
                        "Bad Request",
                        &serde_json::json!({ "ok": false, "error": format!("Invalid JSON body: {e}") }),
                    );
                }
            };
            if chat_body.prompt.trim().is_empty() {
                return send_json(
                    &mut stream,
                    400,
                    "Bad Request",
                    &serde_json::json!({ "ok": false, "error": "Prompt cannot be empty" }),
                );
            }

            let secrets = app.state::<SecretsState>();
            let blocking_req = BlockingChatRequest {
                profile_id: chat_body.profile_id,
                prompt: chat_body.prompt,
                system_prompt: chat_body.system_prompt,
            };

            let resp = tauri::async_runtime::block_on(run_chat_blocking(
                &app,
                &secrets,
                blocking_req,
            ));

            let status = if resp.ok { 200 } else { 502 };
            let status_text = if resp.ok { "OK" } else { "Bad Gateway" };
            let val = serde_json::json!({
                "ok": resp.ok,
                "content": resp.content,
                "model": resp.model,
                "error": resp.error,
            });
            send_json(&mut stream, status, status_text, &val)
        }

        ("POST", "/api/v1/actions/trim-ram") => {
            #[cfg(target_os = "windows")]
            unsafe {
                use windows_sys::Win32::System::ProcessStatus::EmptyWorkingSet;
                use windows_sys::Win32::System::Threading::GetCurrentProcess;
                let _ = EmptyWorkingSet(GetCurrentProcess());
            }
            send_json(&mut stream, 200, "OK", &serde_json::json!({ "ok": true }))
        }

        ("POST", "/api/v1/actions/stop-backend") => {
            let backend_state = app.state::<BackendProcess>();
            match stop_antigravity_backend(backend_state) {
                Ok(()) => send_json(&mut stream, 200, "OK", &serde_json::json!({ "ok": true })),
                Err(e) => send_json(
                    &mut stream,
                    500,
                    "Internal Server Error",
                    &serde_json::json!({ "ok": false, "error": e }),
                ),
            }
        }

        _ => send_json(
            &mut stream,
            404,
            "Not Found",
            &serde_json::json!({ "ok": false, "error": "Unknown endpoint" }),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constant_time_eq_verifies_equal_and_mismatched_tokens() {
        assert!(constant_time_eq(b"abcdef012345", b"abcdef012345"));
        assert!(!constant_time_eq(b"abcdef012345", b"abcdef012346"));
        assert!(!constant_time_eq(b"abcdef", b"abcdef01"));
        assert!(!constant_time_eq(b"", b"a"));
        assert!(constant_time_eq(b"", b""));
    }

    #[test]
    fn bearer_auth_rejects_missing_or_wrong_tokens() {
        let token = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        assert!(verify_bearer_auth(Some(&format!("Bearer {token}")), Some(token)));
        assert!(verify_bearer_auth(Some(&format!("bearer {token}")), Some(token)));
        assert!(!verify_bearer_auth(None, Some(token)));
        assert!(!verify_bearer_auth(Some("Basic abc"), Some(token)));
        assert!(!verify_bearer_auth(Some("Bearer wrong"), Some(token)));
        assert!(!verify_bearer_auth(Some(&format!("Bearer {token}")), None));
    }

    #[test]
    fn path_containment_blocks_traversal_and_outside_paths() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let allowed_root = tmp.path().join("workspace");
        let outside_dir = tmp.path().join("outside");
        std::fs::create_dir_all(&allowed_root).expect("create workspace");
        std::fs::create_dir_all(&outside_dir).expect("create outside");

        let allowed_file = allowed_root.join("main.rs");
        let secret_file = outside_dir.join("secret.txt");
        std::fs::write(&allowed_file, b"fn main() {}").expect("write allowed");
        std::fs::write(&secret_file, b"top-secret").expect("write secret");

        let registry = WorkspaceRegistry::default();
        registry.authorize(&allowed_root).expect("authorize root");

        let ok_res = resolve_authorized_path(&registry, &allowed_file.to_string_lossy());
        assert!(ok_res.is_ok(), "expected authorized file to pass");

        let traversal = format!("{}/../outside/secret.txt", allowed_root.to_string_lossy());
        let err_traversal = resolve_authorized_path(&registry, &traversal);
        assert!(
            matches!(err_traversal, Err(PathAccessError::Forbidden(_))),
            "expected traversal to be Forbidden, got: {err_traversal:?}"
        );

        let err_outside = resolve_authorized_path(&registry, &secret_file.to_string_lossy());
        assert!(
            matches!(err_outside, Err(PathAccessError::Forbidden(_))),
            "expected outside path to be Forbidden, got: {err_outside:?}"
        );
    }
}
