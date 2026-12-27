// Copyright (c) 2026 utkarshlakhera07
// Licensed under the GNU GPLv3 (see LICENSE).

import { Channel, invoke } from "@tauri-apps/api/core";
import { create } from "zustand";
import {
  type ApiProfileView,
  type ChatMessagePayload,
  type CustomChatEvent,
  type CustomChatMessage,
  type CustomChatResponse,
  SLASH_COMMANDS,
} from "./types";

const MAX_CONTEXT_CHARS = 32_000;

function makeId(prefix: string): string {
  if (typeof crypto !== "undefined" && typeof crypto.randomUUID === "function") {
    return `${prefix}-${crypto.randomUUID()}`;
  }
  return `${prefix}-${Date.now()}-${Math.random().toString(36).slice(2, 10)}`;
}

async function readActiveFileContext(path: string): Promise<string | null> {
  try {
    const res = await invoke<{
      kind: "text" | "binary" | "toolarge";
      content?: string;
    }>("fs_read_file", { path });
    if (res.kind !== "text" || typeof res.content !== "string") {
      return null;
    }
    const truncated =
      res.content.length > MAX_CONTEXT_CHARS
        ? `${res.content.slice(0, MAX_CONTEXT_CHARS)}\n... [truncated]`
        : res.content;
    return `Active File (${path}):\n\`\`\`\n${truncated}\n\`\`\``;
  } catch {
    return null;
  }
}

async function readGitDiffContext(workspaceRoot: string): Promise<string | null> {
  try {
    let res = await invoke<{ diffText: string; truncated: boolean }>(
      "git_diff",
      {
        repoRoot: workspaceRoot,
        path: null,
        staged: false,
      },
    );
    if (!res.diffText.trim()) {
      res = await invoke<{ diffText: string; truncated: boolean }>("git_diff", {
        repoRoot: workspaceRoot,
        path: null,
        staged: true,
      });
    }
    if (!res.diffText.trim()) {
      return null;
    }
    const truncated =
      res.diffText.length > MAX_CONTEXT_CHARS
        ? `${res.diffText.slice(0, MAX_CONTEXT_CHARS)}\n... [truncated]`
        : res.diffText;
    return `Git Diff (${workspaceRoot}):\n\`\`\`diff\n${truncated}\n\`\`\``;
  } catch {
    return null;
  }
}

export interface SendChatOptions {
  prompt: string;
  modelOverride?: string | null;
  workspaceRoot?: string | null;
  activeFilePath?: string | null;
  includeActiveFile?: boolean;
  includeGitDiff?: boolean;
}

interface CustomChatStoreState {
  profiles: ApiProfileView[];
  profilesLoading: boolean;
  selectedProfileId: string | null;
  messages: CustomChatMessage[];
  isStreaming: boolean;
  activeRequestId: string | null;
  error: string | null;

  loadProfiles: () => Promise<void>;
  setSelectedProfileId: (id: string | null) => void;
  clearMessages: () => void;
  sendMessage: (opts: SendChatOptions) => Promise<void>;
  cancelActiveRequest: () => Promise<void>;
}

export const useCustomChatStore = create<CustomChatStoreState>((set, get) => ({
  profiles: [],
  profilesLoading: false,
  selectedProfileId: null,
  messages: [],
  isStreaming: false,
  activeRequestId: null,
  error: null,

  loadProfiles: async () => {
    set({ profilesLoading: true });
    try {
      const profiles = await invoke<ApiProfileView[]>("api_profiles_list");
      const currentSelected = get().selectedProfileId;
      const stillExists =
        currentSelected && profiles.some((p) => p.id === currentSelected);
      const nextSelected = stillExists
        ? currentSelected
        : (profiles.find((p) => p.is_active)?.id ?? profiles[0]?.id ?? null);
      set({
        profiles,
        selectedProfileId: nextSelected,
        profilesLoading: false,
      });
    } catch (err) {
      set({
        profilesLoading: false,
        error: String(err),
      });
    }
  },

  setSelectedProfileId: (id) => {
    set({ selectedProfileId: id });
  },

  clearMessages: () => {
    if (get().isStreaming) return;
    set({ messages: [], error: null });
  },

  cancelActiveRequest: async () => {
    const reqId = get().activeRequestId;
    if (!reqId) return;
    try {
      await invoke("custom_chat_cancel", { requestId: reqId });
    } catch {
      // Ignore if request already finished
    }
  },

  sendMessage: async (opts) => {
    const trimmed = opts.prompt.trim();
    if (!trimmed || get().isStreaming) return;

    const { profiles, selectedProfileId, messages } = get();
    const activeProfile =
      profiles.find((p) => p.id === selectedProfileId) ??
      profiles.find((p) => p.is_active) ??
      profiles[0];

    if (!activeProfile) {
      set({
        error:
          "No API profile configured. Add a profile in Settings → API Keys.",
      });
      return;
    }

    if (!activeProfile.has_key) {
      set({
        error: `Profile "${activeProfile.name}" has no API key in OS Keychain.`,
      });
      return;
    }

    // Parse slash command prefix if present
    const firstToken = trimmed.split(/\s+/)[0]?.toLowerCase() ?? "";
    const slashDef = SLASH_COMMANDS.find((c) => c.command === firstToken);

    const wantsActiveFile =
      Boolean(opts.includeActiveFile) ||
      trimmed.includes("@active-file") ||
      Boolean(slashDef?.autoIncludeActiveFile && opts.activeFilePath);
    const wantsGitDiff =
      Boolean(opts.includeGitDiff) ||
      trimmed.includes("@git-diff") ||
      Boolean(slashDef?.autoIncludeDiff && opts.workspaceRoot);

    const contextBlocks: string[] = [];
    const contextTags: string[] = [];

    if (wantsActiveFile && opts.activeFilePath) {
      const fileCtx = await readActiveFileContext(opts.activeFilePath);
      if (fileCtx) {
        contextBlocks.push(fileCtx);
        contextTags.push("@active-file");
      }
    }

    if (wantsGitDiff && opts.workspaceRoot) {
      const diffCtx = await readGitDiffContext(opts.workspaceRoot);
      if (diffCtx) {
        contextBlocks.push(diffCtx);
        contextTags.push("@git-diff");
      }
    }

    const bodyPrompt =
      slashDef && trimmed.toLowerCase() === slashDef.command
        ? `${slashDef.label}: please analyze the provided workspace context.`
        : trimmed;

    const payloadContent =
      contextBlocks.length > 0
        ? `${bodyPrompt}\n\n---\nWorkspace Context:\n\n${contextBlocks.join("\n\n")}`
        : bodyPrompt;

    const baseSystemPrompt = [
      "You are AeroCode Direct AI Assistant, a fast, accurate software engineering assistant embedded in AeroCode IDE.",
      opts.workspaceRoot ? `Active workspace root: ${opts.workspaceRoot}` : "",
      opts.activeFilePath ? `Active editor file: ${opts.activeFilePath}` : "",
      slashDef?.systemHint ?? "",
    ]
      .filter(Boolean)
      .join("\n\n");

    const requestId = makeId("chat");
    const userMsgId = makeId("user");
    const assistantMsgId = makeId("assistant");

    const userMsg: CustomChatMessage = {
      id: userMsgId,
      role: "user",
      content: trimmed,
      rawInput: payloadContent,
      timestamp: Date.now(),
      contextTags,
    };

    const assistantMsg: CustomChatMessage = {
      id: assistantMsgId,
      role: "assistant",
      content: "",
      timestamp: Date.now(),
      model: opts.modelOverride?.trim() || activeProfile.model,
      provider: activeProfile.provider,
      isStreaming: true,
    };

    const historyPayloads: ChatMessagePayload[] = [
      ...messages
        .filter((m) => !m.error && m.content.trim().length > 0)
        .map((m) => ({
          role: m.role,
          content: m.role === "user" && m.rawInput ? m.rawInput : m.content,
        })),
      { role: "user", content: payloadContent },
    ];

    set({
      messages: [...messages, userMsg, assistantMsg],
      isStreaming: true,
      activeRequestId: requestId,
      error: null,
    });

    const onChunk = new Channel<CustomChatEvent>();
    onChunk.onmessage = (event) => {
      if (event.type === "started") {
        set((state) => ({
          messages: state.messages.map((m) =>
            m.id === assistantMsgId
              ? { ...m, model: event.model, provider: event.provider }
              : m,
          ),
        }));
      } else if (event.type === "delta") {
        set((state) => ({
          messages: state.messages.map((m) =>
            m.id === assistantMsgId
              ? { ...m, content: m.content + event.text }
              : m,
          ),
        }));
      } else if (event.type === "done") {
        set((state) => ({
          messages: state.messages.map((m) =>
            m.id === assistantMsgId
              ? {
                  ...m,
                  content: event.full_text || m.content,
                  isStreaming: false,
                  cancelled: event.cancelled,
                }
              : m,
          ),
          isStreaming: false,
          activeRequestId: null,
        }));
      } else if (event.type === "error") {
        set((state) => ({
          messages: state.messages.map((m) =>
            m.id === assistantMsgId
              ? { ...m, isStreaming: false, error: event.message }
              : m,
          ),
          isStreaming: false,
          activeRequestId: null,
          error: event.message,
        }));
      }
    };

    try {
      const response = await invoke<CustomChatResponse>("custom_chat_send", {
        request: {
          request_id: requestId,
          profile_id: activeProfile.id,
          model_override: opts.modelOverride?.trim() || null,
          system_prompt: baseSystemPrompt,
          messages: historyPayloads,
          max_tokens: null,
          temperature: null,
        },
        onChunk,
      });

      set((state) => ({
        messages: state.messages.map((m) =>
          m.id === assistantMsgId
            ? {
                ...m,
                content: response.content || m.content,
                model: response.model,
                isStreaming: false,
                cancelled: response.cancelled,
              }
            : m,
        ),
        isStreaming: false,
        activeRequestId: null,
      }));
    } catch (err) {
      const msg = String(err);
      set((state) => ({
        messages: state.messages.map((m) =>
          m.id === assistantMsgId
            ? { ...m, isStreaming: false, error: m.error || msg }
            : m,
        ),
        isStreaming: false,
        activeRequestId: null,
        error: msg,
      }));
    }
  },
}));
