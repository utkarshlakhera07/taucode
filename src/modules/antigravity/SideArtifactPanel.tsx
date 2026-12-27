// Copyright (c) 2026 Utkarsh (modified on top of TauCode, GPL-3.0-only)

import { Button } from "@/components/ui/button";
import { native, type ReadResult } from "@/lib/native";
import { cn } from "@/lib/utils";
import { EditorPane, type EditorPaneHandle } from "@/modules/editor/EditorPane";
import { MarkdownRenderer } from "@/modules/markdown/MarkdownRenderer";
import {
  ArrowReloadHorizontalIcon,
  Cancel01Icon,
  File02Icon,
  LinkSquare02Icon,
  SourceCodeIcon,
} from "@hugeicons/core-free-icons";
import { HugeiconsIcon } from "@hugeicons/react";
import { useEffect, useRef, useState } from "react";
import { useAntigravityStore } from "./store";

type LoadState =
  | { kind: "loading" }
  | { kind: "ready"; content: string }
  | { kind: "binary"; size: number }
  | { kind: "toolarge"; size: number; limit: number }
  | { kind: "error"; message: string };

export interface SideArtifactPanelProps {
  onOpenInTab?: (path: string, line?: number, title?: string) => void;
  className?: string;
}

export function SideArtifactPanel({
  onOpenInTab,
  className,
}: SideArtifactPanelProps) {
  const artifact = useAntigravityStore((s) => s.artifact);
  const closeSidePanel = useAntigravityStore((s) => s.closeSidePanel);
  const setArtifactViewMode = useAntigravityStore((s) => s.setArtifactViewMode);

  const [loadState, setLoadState] = useState<LoadState>({ kind: "loading" });
  const [reloadSeq, setReloadSeq] = useState(0);
  const editorRef = useRef<EditorPaneHandle>(null);

  const artifactPath = artifact?.path ?? "";
  const isMarkdown = /\.(md|markdown)$/i.test(artifactPath);
  const effectiveMode: "rendered" | "raw" =
    isMarkdown && artifact?.viewMode === "rendered" ? "rendered" : "raw";

  useEffect(() => {
    if (!artifactPath || effectiveMode !== "rendered") return;
    let cancelled = false;
    setLoadState({ kind: "loading" });
    native
      .readFile(artifactPath)
      .then((res: ReadResult) => {
        if (cancelled) return;
        if (res.kind === "text") {
          setLoadState({ kind: "ready", content: res.content });
        } else if (res.kind === "binary") {
          setLoadState({ kind: "binary", size: res.size });
        } else {
          setLoadState({
            kind: "toolarge",
            size: res.size,
            limit: res.limit,
          });
        }
      })
      .catch((err) => {
        if (!cancelled) {
          setLoadState({ kind: "error", message: String(err) });
        }
      });

    return () => {
      cancelled = true;
    };
  }, [artifactPath, effectiveMode, reloadSeq]);

  useEffect(() => {
    if (!artifact?.line || effectiveMode !== "raw") return;
    const targetLine = artifact.line;
    editorRef.current?.gotoLine(targetLine);
    const timer = window.setTimeout(() => {
      editorRef.current?.gotoLine(targetLine);
    }, 150);
    return () => window.clearTimeout(timer);
  }, [artifact?.path, artifact?.line, effectiveMode]);

  if (!artifact) {
    return null;
  }

  return (
    <div
      className={cn(
        "flex h-full min-h-0 w-full flex-col bg-card text-foreground",
        className,
      )}
    >
      {/* Header Bar */}
      <div className="flex h-9 shrink-0 items-center justify-between gap-2 border-b border-border/60 bg-card px-2.5">
        <div className="flex min-w-0 items-center gap-1.5">
          <HugeiconsIcon
            icon={isMarkdown ? File02Icon : SourceCodeIcon}
            size={14}
            className="shrink-0 text-muted-foreground"
          />
          <span
            className="truncate text-xs font-medium text-foreground"
            title={artifact.path}
          >
            {artifact.title}
          </span>
          {artifact.line ? (
            <span className="shrink-0 rounded bg-muted/60 px-1 py-0.5 font-mono text-[10px] text-muted-foreground">
              L{artifact.line}
            </span>
          ) : null}
        </div>

        <div className="flex shrink-0 items-center gap-1">
          {isMarkdown && (
            <div className="inline-flex items-center rounded-md border border-border/60 bg-background/70 p-0.5 text-[11px]">
              <button
                type="button"
                onClick={() => setArtifactViewMode("rendered")}
                className={cn(
                  "rounded px-1.5 py-0.5 transition-colors cursor-pointer",
                  effectiveMode === "rendered"
                    ? "bg-accent text-foreground font-medium"
                    : "text-muted-foreground hover:text-foreground",
                )}
              >
                Rendered
              </button>
              <button
                type="button"
                onClick={() => setArtifactViewMode("raw")}
                className={cn(
                  "rounded px-1.5 py-0.5 transition-colors cursor-pointer",
                  effectiveMode === "raw"
                    ? "bg-accent text-foreground font-medium"
                    : "text-muted-foreground hover:text-foreground",
                )}
              >
                Raw
              </button>
            </div>
          )}

          <Button
            type="button"
            variant="ghost"
            size="icon"
            className="size-6 rounded text-muted-foreground hover:text-foreground"
            onClick={() => {
              if (effectiveMode === "rendered") {
                setReloadSeq((s) => s + 1);
              } else {
                editorRef.current?.reload();
              }
            }}
            title="Reload artifact"
          >
            <HugeiconsIcon icon={ArrowReloadHorizontalIcon} size={13} />
          </Button>

          {onOpenInTab && (
            <Button
              type="button"
              variant="ghost"
              size="sm"
              className="h-6 gap-1 rounded px-1.5 text-[11px] text-muted-foreground hover:text-foreground"
              onClick={() =>
                onOpenInTab(artifact.path, artifact.line, artifact.title)
              }
              title="Open in main editor tab"
            >
              <HugeiconsIcon icon={LinkSquare02Icon} size={12} />
              <span className="hidden sm:inline">Open in Tab</span>
            </Button>
          )}

          <Button
            type="button"
            variant="ghost"
            size="icon"
            className="size-6 rounded text-muted-foreground hover:text-foreground"
            onClick={closeSidePanel}
            title="Close side panel"
            aria-label="Close side panel"
          >
            <HugeiconsIcon icon={Cancel01Icon} size={13} />
          </Button>
        </div>
      </div>

      {/* Body */}
      <div className="relative min-h-0 flex-1 overflow-hidden bg-background">
        {effectiveMode === "rendered" ? (
          <div className="h-full w-full overflow-auto px-5 py-4">
            {loadState.kind === "loading" && (
              <p className="text-xs text-muted-foreground">Loading artifact…</p>
            )}
            {loadState.kind === "error" && (
              <div className="rounded-md border border-destructive/30 bg-destructive/10 p-3 text-xs text-destructive">
                Failed to load file: {loadState.message}
              </div>
            )}
            {loadState.kind === "binary" && (
              <p className="text-xs text-muted-foreground">
                Binary file ({loadState.size} bytes) — cannot render as markdown.
              </p>
            )}
            {loadState.kind === "toolarge" && (
              <p className="text-xs text-muted-foreground">
                File is too large ({loadState.size} bytes; limit {loadState.limit}).
              </p>
            )}
            {loadState.kind === "ready" && (
              <MarkdownRenderer content={loadState.content} />
            )}
          </div>
        ) : (
          <EditorPane
            key={artifact.path}
            ref={editorRef}
            path={artifact.path}
          />
        )}
      </div>
    </div>
  );
}
