// Copyright (c) 2026 Utkarsh (modified on top of TauCode, GPL-3.0-only)

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import {
  Popover,
  PopoverContent,
  PopoverTrigger,
} from "@/components/ui/popover";
import { cn } from "@/lib/utils";
import {
  ArrowReloadHorizontalIcon,
  Cancel01Icon,
  Globe02Icon,
  LinkSquare02Icon,
} from "@hugeicons/core-free-icons";
import { HugeiconsIcon } from "@hugeicons/react";
import { invoke } from "@tauri-apps/api/core";
import { openUrl } from "@tauri-apps/plugin-opener";
import { type ReactNode, useCallback, useEffect, useState } from "react";

export interface BrowserStatus {
  is_open: boolean;
  current_url: string | null;
  profile_path: string;
}

interface Bookmark {
  label: string;
  url: string;
}

const PINNED_BOOKMARKS: readonly Bookmark[] = [
  { label: "Gmail", url: "https://mail.google.com" },
  { label: "GitHub", url: "https://github.com" },
  { label: "Google AI Studio", url: "https://aistudio.google.com" },
  { label: "Docs", url: "https://devdocs.io" },
  { label: "localhost:5173", url: "http://localhost:5173" },
];

function normalizeBrowserInput(raw: string): string | null {
  const trimmed = raw.trim();
  if (!trimmed) return null;
  if (/^https?:\/\//i.test(trimmed)) return trimmed;
  if (/^(javascript|file|data|vbscript):/i.test(trimmed)) return null;
  if (/^(localhost|127\.0\.0\.1)(:\d+)?(\/|$)/i.test(trimmed)) {
    return `http://${trimmed}`;
  }
  if (/^[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}(:\d+)?(\/|$)/.test(trimmed)) {
    return `https://${trimmed}`;
  }
  return null;
}

export interface BrowserLauncherPopoverProps {
  trigger?: ReactNode;
  open?: boolean;
  onOpenChange?: (open: boolean) => void;
  className?: string;
}

export function BrowserLauncherPopover({
  trigger,
  open: controlledOpen,
  onOpenChange,
  className,
}: BrowserLauncherPopoverProps) {
  const [uncontrolledOpen, setUncontrolledOpen] = useState(false);
  const isOpenPopover = controlledOpen ?? uncontrolledOpen;
  const setOpenPopover = useCallback(
    (next: boolean) => {
      if (controlledOpen === undefined) setUncontrolledOpen(next);
      onOpenChange?.(next);
    },
    [controlledOpen, onOpenChange],
  );

  const [status, setStatus] = useState<BrowserStatus | null>(null);
  const [urlInput, setUrlInput] = useState("https://mail.google.com");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const refreshStatus = useCallback(async () => {
    try {
      const res = await invoke<BrowserStatus>("browser_status");
      setStatus(res);
      if (res.current_url) {
        setUrlInput(res.current_url);
      }
      setError(null);
    } catch (err) {
      setError(String(err));
    }
  }, []);

  useEffect(() => {
    if (isOpenPopover) {
      void refreshStatus();
    }
  }, [isOpenPopover, refreshStatus]);

  const handleOpenOrNavigate = useCallback(
    async (explicitUrl?: string) => {
      setBusy(true);
      setError(null);
      try {
        let target: string | null = null;
        if (explicitUrl !== undefined) {
          target = normalizeBrowserInput(explicitUrl);
          if (!target) {
            setError("Enter a valid http:// or https:// URL.");
            setBusy(false);
            return;
          }
          setUrlInput(target);
        } else {
          const normalized = normalizeBrowserInput(urlInput);
          if (urlInput.trim() && !normalized) {
            setError("Enter a valid http:// or https:// URL.");
            setBusy(false);
            return;
          }
          target = normalized;
        }

        const next = await invoke<BrowserStatus>("browser_open", {
          url: target,
        });
        setStatus(next);
        if (next.current_url) setUrlInput(next.current_url);
      } catch (err) {
        setError(String(err));
      } finally {
        setBusy(false);
      }
    },
    [urlInput],
  );

  const handleCloseBrowser = useCallback(async () => {
    setBusy(true);
    setError(null);
    try {
      await invoke("browser_close");
      await refreshStatus();
    } catch (err) {
      setError(String(err));
    } finally {
      setBusy(false);
    }
  }, [refreshStatus]);

  const handleOpenExternal = useCallback(async () => {
    setError(null);
    const target =
      normalizeBrowserInput(urlInput) ??
      status?.current_url ??
      "https://mail.google.com";
    try {
      await openUrl(target);
    } catch (err) {
      setError(String(err));
    }
  }, [urlInput, status?.current_url]);

  const browserActive = Boolean(status?.is_open);

  return (
    <Popover open={isOpenPopover} onOpenChange={setOpenPopover}>
      <PopoverTrigger asChild>
        {trigger ?? (
          <Button
            variant="ghost"
            size="icon"
            className={cn(
              "relative size-7 shrink-0 rounded-md text-muted-foreground hover:bg-accent hover:text-foreground",
              browserActive && "text-foreground bg-accent/60",
              className,
            )}
            title="AeroCode Permanent Browser"
            aria-label="Open Permanent Browser Launcher"
          >
            <HugeiconsIcon icon={Globe02Icon} size={15} strokeWidth={1.75} />
            {browserActive && (
              <span className="absolute right-1 top-1 size-1.5 rounded-full bg-emerald-400" />
            )}
          </Button>
        )}
      </PopoverTrigger>
      <PopoverContent
        align="end"
        sideOffset={8}
        className="w-[340px] rounded-xl border border-border/70 bg-popover p-3.5 shadow-2xl gap-3"
      >
        {/* Header & RAM Status */}
        <div className="flex items-center justify-between gap-2">
          <div className="flex items-center gap-2 min-w-0">
            <div className="flex size-7 shrink-0 items-center justify-center rounded-lg bg-accent/70 text-foreground">
              <HugeiconsIcon icon={Globe02Icon} size={15} strokeWidth={1.8} />
            </div>
            <div className="min-w-0">
              <div className="text-xs font-semibold text-foreground leading-tight">
                Shared Permanent Browser
              </div>
              <div className="flex items-center gap-1.5 text-[11px] text-muted-foreground mt-0.5">
                <span
                  className={cn(
                    "inline-block size-1.5 rounded-full shrink-0",
                    browserActive ? "bg-emerald-400" : "bg-muted-foreground/50",
                  )}
                />
                <span className="truncate">
                  {browserActive ? "Active" : "Closed (0 MB renderer RAM)"}
                </span>
              </div>
            </div>
          </div>

          <Button
            variant="ghost"
            size="icon"
            className="size-6 shrink-0 text-muted-foreground hover:text-foreground"
            onClick={() => void refreshStatus()}
            disabled={busy}
            title="Refresh browser status"
          >
            <HugeiconsIcon
              icon={ArrowReloadHorizontalIcon}
              size={13}
              strokeWidth={1.8}
            />
          </Button>
        </div>

        {/* URL Bar */}
        <form
          className="flex items-center gap-1.5"
          onSubmit={(e) => {
            e.preventDefault();
            void handleOpenOrNavigate(urlInput);
          }}
        >
          <Input
            type="text"
            value={urlInput}
            onChange={(e) => setUrlInput(e.target.value)}
            placeholder="https://mail.google.com"
            className="h-8 flex-1 bg-background/80 text-xs font-mono border-border/60"
            spellCheck={false}
          />
          <Button
            type="submit"
            size="sm"
            disabled={busy}
            className="h-8 px-2.5 text-xs shrink-0"
          >
            Go
          </Button>
        </form>

        {/* Pinned Quick Bookmarks */}
        <div className="flex flex-col gap-1.5">
          <div className="text-[10px] font-medium uppercase tracking-wider text-muted-foreground">
            Pinned Bookmarks
          </div>
          <div className="flex flex-wrap gap-1.5">
            {PINNED_BOOKMARKS.map((bm) => (
              <button
                key={bm.url}
                type="button"
                disabled={busy}
                onClick={() => void handleOpenOrNavigate(bm.url)}
                className="rounded-md border border-border/60 bg-card/80 px-2 py-1 text-[11px] text-foreground/90 hover:bg-accent hover:text-foreground transition-colors cursor-pointer disabled:opacity-50"
                title={bm.url}
              >
                {bm.label}
              </button>
            ))}
          </div>
        </div>

        {error && (
          <div className="rounded-md border border-destructive/30 bg-destructive/10 px-2.5 py-1.5 text-[11px] text-destructive break-words">
            {error}
          </div>
        )}

        {/* Controls */}
        <div className="flex items-center justify-between gap-1.5 pt-1 border-t border-border/50">
          <Button
            type="button"
            size="sm"
            disabled={busy}
            onClick={() => void handleOpenOrNavigate()}
            className="h-7 flex-1 text-[11px]"
          >
            Open / Focus
          </Button>

          <Button
            type="button"
            variant="outline"
            size="sm"
            disabled={busy || !browserActive}
            onClick={() => void handleCloseBrowser()}
            className="h-7 gap-1 px-2 text-[11px] border-border/60"
            title="Close browser window to release renderer RAM (keeps cookies & logins)"
          >
            <HugeiconsIcon icon={Cancel01Icon} size={12} />
            <span>Close (Free RAM)</span>
          </Button>

          <Button
            type="button"
            variant="ghost"
            size="icon"
            disabled={busy}
            onClick={() => void handleOpenExternal()}
            className="size-7 shrink-0 text-muted-foreground hover:text-foreground"
            title="Open External (system default browser)"
            aria-label="Open External"
          >
            <HugeiconsIcon icon={LinkSquare02Icon} size={14} />
          </Button>
        </div>

        {status?.profile_path && (
          <div
            className="truncate text-[10px] text-muted-foreground/75 font-mono"
            title={status.profile_path}
          >
            Profile: {status.profile_path}
          </div>
        )}
      </PopoverContent>
    </Popover>
  );
}
