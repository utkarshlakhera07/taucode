// Copyright (c) 2026 Utkarsh (modified on top of TauCode, GPL-3.0-only)
// Compact StatusBar pill + popover for live RAM, backend status, and local usage summary.

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import {
  Popover,
  PopoverContent,
  PopoverTrigger,
} from "@/components/ui/popover";
import { Progress } from "@/components/ui/progress";
import {
  AlertCircleIcon,
  Cancel01Icon,
  CheckmarkCircle01Icon,
  Refresh01Icon,
  ServerStack03Icon,
} from "@hugeicons/core-free-icons";
import { HugeiconsIcon } from "@hugeicons/react";
import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useState } from "react";

interface LocalUsageSummary {
  exists: boolean;
  path: string | null;
  conversations: number;
  files: number;
  total_bytes: number;
  last_modified_unix_secs: number | null;
  truncated: boolean;
}

interface RuntimeStats {
  app_pid: number;
  app_rss_bytes: number | null;
  backend_running: boolean;
  backend_pid: number | null;
  backend_rss_bytes: number | null;
  backend_workspace: string | null;
  system_total_bytes: number | null;
  system_available_bytes: number | null;
  system_memory_load_pct: number | null;
  local_usage: LocalUsageSummary;
}

interface AntigravityStatus {
  installed: boolean;
  version: string | null;
  latest_version: string | null;
  update_available: boolean;
  executable_path: string | null;
}

const IS_WINDOWS =
  typeof navigator !== "undefined" &&
  /Win/i.test(navigator.platform || navigator.userAgent);

const CLOSED_POLL_MS = 30_000;
const OPEN_POLL_MS = 5_000;

function formatBytes(bytes: number | null | undefined): string {
  if (bytes == null || !Number.isFinite(bytes) || bytes < 0) return "—";
  const mib = bytes / (1024 * 1024);
  if (mib >= 1024) return `${(mib / 1024).toFixed(2)} GB`;
  if (mib >= 1) return `${Math.round(mib)} MB`;
  return `${Math.round(bytes / 1024)} KB`;
}

function formatRelativeTime(unixSecs: number | null): string {
  if (!unixSecs) return "—";
  const diff = Math.max(0, Math.floor(Date.now() / 1000) - unixSecs);
  if (diff < 60) return "just now";
  if (diff < 3600) return `${Math.floor(diff / 60)}m ago`;
  if (diff < 86_400) return `${Math.floor(diff / 3600)}h ago`;
  return `${Math.floor(diff / 86_400)}d ago`;
}

function loadDotClass(loadPct: number | null | undefined): string {
  if (loadPct == null) return "bg-muted-foreground/60";
  if (loadPct >= 85) return "bg-destructive";
  if (loadPct >= 70) return "bg-amber-500";
  return "bg-emerald-500";
}

export function RuntimeStatsPill() {
  const [open, setOpen] = useState(false);
  const [stats, setStats] = useState<RuntimeStats | null>(null);
  const [agyStatus, setAgyStatus] = useState<AntigravityStatus | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async (includeAgy = false) => {
    try {
      const nextStats = await invoke<RuntimeStats>("get_runtime_stats");
      setStats(nextStats);
      setError(null);
      if (includeAgy) {
        try {
          const nextAgy = await invoke<AntigravityStatus>(
            "get_antigravity_status",
          );
          setAgyStatus(nextAgy);
        } catch {
          // Keep previous Antigravity status if manifest check fails offline.
        }
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  }, []);

  useEffect(() => {
    void refresh(open);
    const interval = window.setInterval(
      () => void refresh(false),
      open ? OPEN_POLL_MS : CLOSED_POLL_MS,
    );
    return () => window.clearInterval(interval);
  }, [open, refresh]);

  const handleTrimMemory = useCallback(async () => {
    setBusy(true);
    try {
      await invoke("trim_process_memory");
      await refresh(false);
    } finally {
      setBusy(false);
    }
  }, [refresh]);

  const handleStopBackend = useCallback(async () => {
    setBusy(true);
    try {
      await invoke("stop_antigravity_backend");
      await refresh(false);
    } finally {
      setBusy(false);
    }
  }, [refresh]);

  const combinedRss =
    (stats?.app_rss_bytes ?? 0) + (stats?.backend_rss_bytes ?? 0);
  const sysUsedBytes =
    stats?.system_total_bytes != null && stats?.system_available_bytes != null
      ? Math.max(0, stats.system_total_bytes - stats.system_available_bytes)
      : null;

  return (
    <Popover open={open} onOpenChange={setOpen}>
      <PopoverTrigger asChild>
        <button
          type="button"
          className="terax-pill-in flex shrink-0 cursor-pointer items-center gap-1.5 text-[10.5px] font-medium tabular-nums text-muted-foreground transition-colors duration-200 hover:text-foreground"
          title="Runtime Memory & Local Usage"
        >
          <span
            className={`size-1.5 rounded-full ${loadDotClass(stats?.system_memory_load_pct)}`}
          />
          <span>
            {stats ? `RAM ${formatBytes(combinedRss || stats.app_rss_bytes)}` : "RAM"}
          </span>
        </button>
      </PopoverTrigger>
      <PopoverContent
        side="top"
        align="end"
        sideOffset={8}
        className="w-80 space-y-3 p-3 text-xs [&_button]:cursor-pointer"
      >
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-1.5 font-medium text-foreground">
            <HugeiconsIcon icon={ServerStack03Icon} size={13} strokeWidth={1.9} />
            <span>Runtime &amp; Local Usage</span>
          </div>
          <Button
            variant="ghost"
            size="icon"
            className="size-6"
            onClick={() => void refresh(true)}
            disabled={busy}
            title="Refresh"
          >
            <HugeiconsIcon icon={Refresh01Icon} size={12} strokeWidth={1.9} />
          </Button>
        </div>

        {error ? (
          <div className="flex items-start gap-1.5 rounded-md border border-destructive/30 bg-destructive/10 p-2 text-[11px] text-destructive">
            <HugeiconsIcon
              icon={AlertCircleIcon}
              size={13}
              strokeWidth={1.9}
              className="mt-0.5 shrink-0"
            />
            <span className="break-words">{error}</span>
          </div>
        ) : null}

        <div className="space-y-1.5">
          <div className="flex items-center justify-between text-[11px]">
            <span className="text-muted-foreground">System RAM</span>
            <span className="font-medium tabular-nums text-foreground">
              {sysUsedBytes != null && stats?.system_total_bytes != null
                ? `${formatBytes(sysUsedBytes)} / ${formatBytes(stats.system_total_bytes)} (${stats.system_memory_load_pct ?? 0}%)`
                : "Unavailable"}
            </span>
          </div>
          {stats?.system_memory_load_pct != null ? (
            <Progress value={stats.system_memory_load_pct} className="h-1.5" />
          ) : null}
        </div>

        <div className="space-y-1.5 border-t border-border/60 pt-2.5 text-[11px]">
          <div className="flex items-center justify-between">
            <span className="text-muted-foreground">
              TauCode Host{" "}
              {stats ? (
                <span className="opacity-70">(PID {stats.app_pid})</span>
              ) : null}
            </span>
            <span className="font-medium tabular-nums text-foreground">
              {formatBytes(stats?.app_rss_bytes)}
            </span>
          </div>

          <div className="flex items-center justify-between">
            <div className="flex items-center gap-1.5 text-muted-foreground">
              <span>Antigravity Backend</span>
              <Badge
                variant={stats?.backend_running ? "secondary" : "outline"}
                className="h-4 px-1.5 text-[10px]"
              >
                {stats?.backend_running ? (
                  <span className="flex items-center gap-0.5 text-emerald-600 dark:text-emerald-400">
                    <HugeiconsIcon
                      icon={CheckmarkCircle01Icon}
                      size={10}
                      strokeWidth={2}
                    />
                    On
                  </span>
                ) : (
                  "Off"
                )}
              </Badge>
            </div>
            <span className="font-medium tabular-nums text-foreground">
              {stats?.backend_running
                ? formatBytes(stats.backend_rss_bytes)
                : "—"}
            </span>
          </div>

          {agyStatus?.version ? (
            <div className="flex items-center justify-between text-[10.5px]">
              <span className="text-muted-foreground">CLI Version</span>
              <span className="tabular-nums text-foreground">
                {agyStatus.version}
                {agyStatus.update_available && agyStatus.latest_version
                  ? ` → ${agyStatus.latest_version}`
                  : ""}
              </span>
            </div>
          ) : null}
        </div>

        <div className="space-y-1 border-t border-border/60 pt-2.5 text-[11px]">
          <div className="font-medium text-foreground">Local Brain History</div>
          {stats?.local_usage.exists ? (
            <>
              <div className="flex items-center justify-between">
                <span className="text-muted-foreground">Conversations</span>
                <span className="tabular-nums text-foreground">
                  {stats.local_usage.conversations}
                </span>
              </div>
              <div className="flex items-center justify-between">
                <span className="text-muted-foreground">Stored Size</span>
                <span className="tabular-nums text-foreground">
                  {formatBytes(stats.local_usage.total_bytes)} (
                  {stats.local_usage.files} files
                  {stats.local_usage.truncated ? "+" : ""})
                </span>
              </div>
              <div className="flex items-center justify-between">
                <span className="text-muted-foreground">Last Active</span>
                <span className="tabular-nums text-foreground">
                  {formatRelativeTime(stats.local_usage.last_modified_unix_secs)}
                </span>
              </div>
            </>
          ) : (
            <div className="text-[10.5px] text-muted-foreground">
              No local session history found yet.
            </div>
          )}
        </div>

        {(IS_WINDOWS || stats?.backend_running) ? (
          <div className="flex items-center gap-1.5 border-t border-border/60 pt-2.5">
            {IS_WINDOWS ? (
              <Button
                variant="outline"
                size="sm"
                className="h-7 flex-1 text-[11px]"
                onClick={() => void handleTrimMemory()}
                disabled={busy}
              >
                Trim RAM
              </Button>
            ) : null}
            {stats?.backend_running ? (
              <Button
                variant="outline"
                size="sm"
                className="h-7 flex-1 gap-1 text-[11px] text-destructive hover:text-destructive"
                onClick={() => void handleStopBackend()}
                disabled={busy}
              >
                <HugeiconsIcon icon={Cancel01Icon} size={11} strokeWidth={2} />
                Stop Backend
              </Button>
            ) : null}
          </div>
        ) : null}

        <p className="text-[10px] leading-snug text-muted-foreground">
          Read-only local stats · Official single-account mode (no proxy or
          token rotation).
        </p>
      </PopoverContent>
    </Popover>
  );
}
