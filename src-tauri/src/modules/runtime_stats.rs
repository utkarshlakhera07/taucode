// Copyright (c) 2026 Utkarsh (modified on top of TauCode, GPL-3.0-only)
// Lightweight, read-only local runtime memory & Antigravity usage stats.
// Intentionally avoids reverse proxies, OAuth token handling, or account rotation.

use crate::modules::antigravity::BackendProcess;
use crate::modules::lsp::rss::rss_bytes;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::State;

const MAX_SCAN_ENTRIES: usize = 20_000;
const MAX_SCAN_DEPTH: usize = 6;

#[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
pub struct LocalUsageSummary {
    pub exists: bool,
    pub path: Option<String>,
    pub conversations: u64,
    pub files: u64,
    pub total_bytes: u64,
    pub last_modified_unix_secs: Option<u64>,
    pub truncated: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct RuntimeStats {
    pub app_pid: u32,
    pub app_rss_bytes: Option<u64>,
    pub backend_running: bool,
    pub backend_pid: Option<u32>,
    pub backend_rss_bytes: Option<u64>,
    pub backend_workspace: Option<String>,
    pub system_total_bytes: Option<u64>,
    pub system_available_bytes: Option<u64>,
    pub system_memory_load_pct: Option<u32>,
    pub local_usage: LocalUsageSummary,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct SystemMemory {
    total_bytes: Option<u64>,
    available_bytes: Option<u64>,
    load_pct: Option<u32>,
}

#[cfg(target_os = "windows")]
fn read_system_memory() -> SystemMemory {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

    unsafe {
        let mut status: MEMORYSTATUSEX = std::mem::zeroed();
        status.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
        if GlobalMemoryStatusEx(&mut status) == 0 {
            return SystemMemory::default();
        }
        SystemMemory {
            total_bytes: Some(status.ullTotalPhys),
            available_bytes: Some(status.ullAvailPhys),
            load_pct: Some(status.dwMemoryLoad),
        }
    }
}

#[cfg(target_os = "linux")]
fn read_system_memory() -> SystemMemory {
    match std::fs::read_to_string("/proc/meminfo") {
        Ok(content) => parse_proc_meminfo(&content),
        Err(_) => SystemMemory::default(),
    }
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
fn read_system_memory() -> SystemMemory {
    SystemMemory::default()
}

#[cfg(any(target_os = "linux", test))]
fn parse_proc_meminfo(content: &str) -> SystemMemory {
    let mut total_kib: Option<u64> = None;
    let mut avail_kib: Option<u64> = None;

    for line in content.lines() {
        let Some((key, rest)) = line.split_once(':') else {
            continue;
        };
        let value = rest
            .split_whitespace()
            .next()
            .and_then(|s| s.parse::<u64>().ok());
        match key.trim() {
            "MemTotal" => total_kib = value,
            "MemAvailable" => avail_kib = value,
            _ => {}
        }
    }

    let total_bytes = total_kib.and_then(|v| v.checked_mul(1024));
    let available_bytes = avail_kib.and_then(|v| v.checked_mul(1024));
    let load_pct = match (total_bytes, available_bytes) {
        (Some(total), Some(avail)) if total > 0 => {
            let used = total.saturating_sub(avail);
            Some(((used as f64 / total as f64) * 100.0).round() as u32)
        }
        _ => None,
    };

    SystemMemory {
        total_bytes,
        available_bytes,
        load_pct,
    }
}

fn system_time_to_unix_secs(time: SystemTime) -> Option<u64> {
    time.duration_since(UNIX_EPOCH).ok().map(|d| d.as_secs())
}

fn scan_local_brain_dir(root: &Path) -> LocalUsageSummary {
    if !root.is_dir() {
        return LocalUsageSummary::default();
    }

    let mut summary = LocalUsageSummary {
        exists: true,
        path: Some(root.to_string_lossy().to_string()),
        ..LocalUsageSummary::default()
    };

    // Immediate subdirectories under `brain/` correspond to local conversations.
    if let Ok(entries) = std::fs::read_dir(root) {
        for entry in entries.flatten() {
            if entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                summary.conversations += 1;
            }
        }
    }

    let mut stack: Vec<(PathBuf, usize)> = vec![(root.to_path_buf(), 0)];
    let mut visited = 0usize;

    while let Some((dir, depth)) = stack.pop() {
        if depth > MAX_SCAN_DEPTH {
            summary.truncated = true;
            continue;
        }
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            visited += 1;
            if visited > MAX_SCAN_ENTRIES {
                summary.truncated = true;
                return summary;
            }
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            // Never follow symlinks to avoid cycles or leaving the local brain dir.
            if file_type.is_symlink() {
                continue;
            }
            let path = entry.path();
            if file_type.is_dir() {
                stack.push((path, depth + 1));
            } else if file_type.is_file() {
                if let Ok(meta) = entry.metadata() {
                    summary.files += 1;
                    summary.total_bytes = summary.total_bytes.saturating_add(meta.len());
                    if let Ok(modified) = meta.modified() {
                        if let Some(secs) = system_time_to_unix_secs(modified) {
                            summary.last_modified_unix_secs = Some(
                                summary
                                    .last_modified_unix_secs
                                    .map_or(secs, |prev| prev.max(secs)),
                            );
                        }
                    }
                }
            }
        }
    }

    summary
}

fn find_local_usage_summary() -> LocalUsageSummary {
    let Some(home) = dirs::home_dir() else {
        return LocalUsageSummary::default();
    };
    let candidates = [
        home.join(".gemini").join("antigravity").join("brain"),
        home.join(".gemini").join("antigravity-ide").join("brain"),
    ];
    for candidate in candidates {
        if candidate.is_dir() {
            return scan_local_brain_dir(&candidate);
        }
    }
    LocalUsageSummary::default()
}

#[tauri::command]
pub async fn get_runtime_stats(
    backend_state: State<'_, BackendProcess>,
) -> Result<RuntimeStats, String> {
    let app_pid = std::process::id();

    let (backend_pid, backend_workspace) = {
        let mut lock = backend_state
            .0
            .lock()
            .map_err(|_| "Backend state mutex poisoned".to_string())?;
        let mut running_pid = None;
        if let Some(child) = lock.child.as_mut() {
            match child.try_wait() {
                Ok(None) => running_pid = Some(child.id()),
                _ => {
                    lock.child = None;
                    lock.current_workspace = None;
                }
            }
        }
        (running_pid, lock.current_workspace.clone())
    };

    let stats = tauri::async_runtime::spawn_blocking(move || {
        let app_rss_bytes = rss_bytes(app_pid);
        let backend_rss_bytes = backend_pid.and_then(rss_bytes);
        let sys_mem = read_system_memory();
        let local_usage = find_local_usage_summary();

        RuntimeStats {
            app_pid,
            app_rss_bytes,
            backend_running: backend_pid.is_some(),
            backend_pid,
            backend_rss_bytes,
            backend_workspace,
            system_total_bytes: sys_mem.total_bytes,
            system_available_bytes: sys_mem.available_bytes,
            system_memory_load_pct: sys_mem.load_pct,
            local_usage,
        }
    })
    .await
    .map_err(|e| format!("Failed to collect runtime stats: {e}"))?;

    Ok(stats)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_proc_meminfo_extracts_totals_and_load() {
        let sample = "\
MemTotal:        4096000 kB
MemFree:          512000 kB
MemAvailable:    1024000 kB
";
        let mem = parse_proc_meminfo(sample);
        assert_eq!(mem.total_bytes, Some(4_096_000 * 1024));
        assert_eq!(mem.available_bytes, Some(1_024_000 * 1024));
        assert_eq!(mem.load_pct, Some(75));
    }

    #[test]
    fn scan_local_brain_dir_counts_conversations_and_bytes() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let conv = tmp.path().join("conv-1");
        std::fs::create_dir_all(&conv).expect("create conv dir");
        std::fs::write(conv.join("notes.md"), b"hello world").expect("write file");

        let summary = scan_local_brain_dir(tmp.path());
        assert!(summary.exists);
        assert_eq!(summary.conversations, 1);
        assert_eq!(summary.files, 1);
        assert_eq!(summary.total_bytes, 11);
        assert!(!summary.truncated);
    }

    #[test]
    fn scan_missing_dir_returns_empty_summary() {
        let missing = Path::new("/definitely/missing/taucode-brain-path");
        let summary = scan_local_brain_dir(missing);
        assert!(!summary.exists);
        assert_eq!(summary.conversations, 0);
        assert_eq!(summary.files, 0);
    }
}
