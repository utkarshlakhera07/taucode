// Copyright (c) 2026 utkarshlakhera07
// Licensed under the GNU GPLv3 (see LICENSE).
// Obsidian dark Custom API / BYOK chat pane (Anthropic, OpenAI, Gemini, OpenAI-compatible).

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { Textarea } from "@/components/ui/textarea";
import { cn } from "@/lib/utils";
import { MarkdownRenderer } from "@/modules/markdown/MarkdownRenderer";
import {
  ArrowRight01Icon,
  Cancel01Icon,
  File02Icon,
  Refresh01Icon,
  Settings01Icon,
  SourceCodeIcon,
} from "@hugeicons/core-free-icons";
import { HugeiconsIcon } from "@hugeicons/react";
import { useEffect, useMemo, useRef, useState } from "react";
import { useCustomChatStore } from "./store";
import { PROVIDER_META, SLASH_COMMANDS } from "./types";

interface Props {
  workspaceRoot?: string | null;
  activeFilePath?: string | null;
  onOpenApiSettings?: () => void;
}

export function CustomChatPane({
  workspaceRoot = null,
  activeFilePath = null,
  onOpenApiSettings,
}: Props) {
  const profiles = useCustomChatStore((s) => s.profiles);
  const profilesLoading = useCustomChatStore((s) => s.profilesLoading);
  const selectedProfileId = useCustomChatStore((s) => s.selectedProfileId);
  const messages = useCustomChatStore((s) => s.messages);
  const isStreaming = useCustomChatStore((s) => s.isStreaming);
  const error = useCustomChatStore((s) => s.error);
  const loadProfiles = useCustomChatStore((s) => s.loadProfiles);
  const setSelectedProfileId = useCustomChatStore((s) => s.setSelectedProfileId);
  const clearMessages = useCustomChatStore((s) => s.clearMessages);
  const sendMessage = useCustomChatStore((s) => s.sendMessage);
  const cancelActiveRequest = useCustomChatStore((s) => s.cancelActiveRequest);

  const [draft, setDraft] = useState("");
  const [includeActiveFile, setIncludeActiveFile] = useState(false);
  const [includeGitDiff, setIncludeGitDiff] = useState(false);
  const endRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    void loadProfiles();
  }, [loadProfiles]);

  useEffect(() => {
    endRef.current?.scrollIntoView({ behavior: "smooth" });
  }, [messages.length, isStreaming]);

  const activeProfile = useMemo(
    () =>
      profiles.find((p) => p.id === selectedProfileId) ??
      profiles.find((p) => p.is_active) ??
      profiles[0] ??
      null,
    [profiles, selectedProfileId],
  );

  const showSlashMenu = draft.startsWith("/") && !draft.includes(" ");
  const matchingSlash = useMemo(() => {
    if (!showSlashMenu) return [];
    const q = draft.toLowerCase();
    return SLASH_COMMANDS.filter((cmd) =>
      cmd.command.toLowerCase().startsWith(q),
    );
  }, [draft, showSlashMenu]);

  const handleSend = () => {
    const trimmed = draft.trim();
    if (!trimmed || isStreaming) return;
    setDraft("");
    void sendMessage({
      prompt: trimmed,
      workspaceRoot,
      activeFilePath,
      includeActiveFile,
      includeGitDiff,
    });
  };

  return (
    <div className="flex h-full min-h-0 flex-col bg-[#0d0d0f] text-foreground">
      {/* Top Toolbar */}
      <div className="flex h-10 shrink-0 items-center justify-between gap-2 border-b border-border/60 bg-card/60 px-3">
        <div className="flex min-w-0 items-center gap-2">
          <span className="text-xs font-semibold tracking-tight text-foreground">
            Custom API Chat
          </span>
          {profiles.length > 0 ? (
            <Select
              value={activeProfile?.id ?? ""}
              onValueChange={(id) => setSelectedProfileId(id)}
            >
              <SelectTrigger size="sm" className="h-7 w-52 text-[11px]">
                <SelectValue placeholder="Select API profile" />
              </SelectTrigger>
              <SelectContent>
                {profiles.map((p) => (
                  <SelectItem key={p.id} value={p.id} className="text-[11px]">
                    {p.name} · {PROVIDER_META[p.provider].label} ({p.model})
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          ) : (
            <Badge variant="outline" className="h-5 text-[10px] text-muted-foreground">
              {profilesLoading ? "Loading..." : "No API profile"}
            </Badge>
          )}
        </div>

        <div className="flex shrink-0 items-center gap-1">
          <Button
            type="button"
            variant="ghost"
            size="sm"
            className="h-7 gap-1 px-2 text-[11px] text-muted-foreground hover:text-foreground"
            onClick={() => void loadProfiles()}
            title="Refresh profiles"
          >
            <HugeiconsIcon icon={Refresh01Icon} size={12} strokeWidth={1.9} />
          </Button>
          {messages.length > 0 ? (
            <Button
              type="button"
              variant="ghost"
              size="sm"
              className="h-7 px-2 text-[11px] text-muted-foreground hover:text-foreground"
              onClick={clearMessages}
            >
              Clear
            </Button>
          ) : null}
          {onOpenApiSettings ? (
            <Button
              type="button"
              variant="outline"
              size="sm"
              className="h-7 gap-1 px-2.5 text-[11px]"
              onClick={onOpenApiSettings}
            >
              <HugeiconsIcon icon={Settings01Icon} size={12} strokeWidth={1.9} />
              API Keys
            </Button>
          ) : null}
        </div>
      </div>

      {/* Message List */}
      <div className="min-h-0 flex-1 overflow-y-auto px-4 py-6">
        <div className="mx-auto flex w-full max-w-3xl flex-col gap-5">
          {messages.length === 0 ? (
            <div className="flex flex-col items-center justify-center gap-3 py-16 text-center">
              <h2 className="text-lg font-semibold tracking-tight text-foreground">
                Bring Your Own API Key
              </h2>
              <p className="max-w-md text-xs leading-relaxed text-muted-foreground">
                Connect Anthropic, OpenAI, Google Gemini, or any OpenAI-compatible
                endpoint (Ollama, LM Studio, OpenRouter). Keys are stored securely
                in your OS Keychain.
              </p>
              <div className="mt-2 flex flex-wrap justify-center gap-1.5">
                {SLASH_COMMANDS.slice(0, 6).map((cmd) => (
                  <button
                    key={cmd.command}
                    type="button"
                    onClick={() => setDraft(`${cmd.command} `)}
                    className="rounded-full border border-border/70 bg-card/70 px-3 py-1 text-[11px] text-muted-foreground transition-colors hover:bg-accent hover:text-foreground cursor-pointer"
                  >
                    <span className="font-mono text-foreground">{cmd.command}</span>{" "}
                    <span>{cmd.label}</span>
                  </button>
                ))}
              </div>
              {!activeProfile && onOpenApiSettings ? (
                <Button
                  type="button"
                  size="sm"
                  className="mt-3 h-8 px-4 text-xs"
                  onClick={onOpenApiSettings}
                >
                  Add First API Key
                </Button>
              ) : null}
            </div>
          ) : (
            messages.map((msg) => (
              <div
                key={msg.id}
                className={cn(
                  "flex flex-col gap-1.5",
                  msg.role === "user" ? "items-end" : "items-start",
                )}
              >
                <div
                  className={cn(
                    "max-w-[88%] rounded-2xl px-4 py-2.5 text-[13.5px] leading-relaxed",
                    msg.role === "user"
                      ? "bg-accent text-foreground whitespace-pre-wrap"
                      : "w-full bg-card/40 text-foreground border border-border/40",
                  )}
                >
                  {msg.role === "assistant" ? (
                    msg.content ? (
                      <MarkdownRenderer content={msg.content} />
                    ) : msg.isStreaming ? (
                      <span className="text-xs text-muted-foreground">
                        Thinking...
                      </span>
                    ) : msg.error ? (
                      <span className="text-xs text-destructive">{msg.error}</span>
                    ) : (
                      <span className="text-xs text-muted-foreground">(empty)</span>
                    )
                  ) : (
                    msg.rawInput ?? msg.content
                  )}
                </div>
                <div className="flex items-center gap-2 px-1 text-[10px] text-muted-foreground">
                  {msg.model ? <span className="font-mono">{msg.model}</span> : null}
                  {msg.cancelled ? <span>Cancelled</span> : null}
                  {msg.contextTags?.map((tag) => (
                    <span
                      key={tag}
                      className="rounded bg-muted/60 px-1.5 py-0.5 text-[9.5px]"
                    >
                      {tag}
                    </span>
                  ))}
                </div>
              </div>
            ))
          )}
          {error ? (
            <div className="rounded-lg border border-destructive/40 bg-destructive/10 px-3 py-2 text-xs text-destructive">
              {error}
            </div>
          ) : null}
          <div ref={endRef} />
        </div>
      </div>

      {/* Composer */}
      <div className="shrink-0 border-t border-border/60 bg-card/40 px-4 py-3">
        <div className="relative mx-auto w-full max-w-3xl space-y-2">
          {matchingSlash.length > 0 ? (
            <div className="absolute bottom-full left-0 right-0 z-20 mb-1.5 rounded-xl border border-border/70 bg-popover p-1.5 shadow-xl">
              {matchingSlash.map((cmd) => (
                <button
                  key={cmd.command}
                  type="button"
                  onClick={() => setDraft(`${cmd.command} `)}
                  className="flex w-full items-center justify-between gap-3 rounded-lg px-2.5 py-1.5 text-left text-xs hover:bg-accent cursor-pointer"
                >
                  <span className="font-mono font-medium text-foreground">
                    {cmd.command}
                  </span>
                  <span className="truncate text-[11px] text-muted-foreground">
                    {cmd.description}
                  </span>
                </button>
              ))}
            </div>
          ) : null}

          <div className="flex flex-wrap items-center gap-1.5">
            <button
              type="button"
              onClick={() => setIncludeActiveFile((v) => !v)}
              className={cn(
                "flex items-center gap-1 rounded-md border px-2 py-0.5 text-[10.5px] transition-colors cursor-pointer",
                includeActiveFile
                  ? "border-primary/50 bg-primary/15 text-foreground"
                  : "border-border/60 bg-background/60 text-muted-foreground hover:text-foreground",
              )}
              title={activeFilePath ?? "No active file"}
            >
              <HugeiconsIcon icon={File02Icon} size={11} strokeWidth={1.9} />
              Active File
            </button>
            <button
              type="button"
              onClick={() => setIncludeGitDiff((v) => !v)}
              className={cn(
                "flex items-center gap-1 rounded-md border px-2 py-0.5 text-[10.5px] transition-colors cursor-pointer",
                includeGitDiff
                  ? "border-primary/50 bg-primary/15 text-foreground"
                  : "border-border/60 bg-background/60 text-muted-foreground hover:text-foreground",
              )}
              title={workspaceRoot ?? "No workspace open"}
            >
              <HugeiconsIcon icon={SourceCodeIcon} size={11} strokeWidth={1.9} />
              Git Diff
            </button>
          </div>

          <div className="flex items-end gap-2 rounded-2xl border border-border/70 bg-background p-2">
            <Textarea
              value={draft}
              onChange={(e) => setDraft(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Enter" && !e.shiftKey) {
                  e.preventDefault();
                  handleSend();
                }
              }}
              placeholder="Ask anything, type / for Claude Code-style actions..."
              className="min-h-[42px] max-h-40 flex-1 resize-none border-0 bg-transparent p-1.5 text-[13px] shadow-none focus-visible:ring-0"
              rows={2}
            />
            {isStreaming ? (
              <Button
                type="button"
                variant="outline"
                size="icon"
                className="size-8 shrink-0 rounded-xl text-destructive"
                onClick={() => void cancelActiveRequest()}
                title="Stop generation"
              >
                <HugeiconsIcon icon={Cancel01Icon} size={15} strokeWidth={2} />
              </Button>
            ) : (
              <Button
                type="button"
                size="icon"
                className="size-8 shrink-0 rounded-xl"
                onClick={handleSend}
                disabled={!draft.trim() || !activeProfile}
                title="Send message"
              >
                <HugeiconsIcon icon={ArrowRight01Icon} size={15} strokeWidth={2} />
              </Button>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
