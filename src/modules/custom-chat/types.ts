// Copyright (c) 2026 utkarshlakhera07
// Licensed under the GNU GPLv3 (see LICENSE).

export type ApiProvider =
  | "anthropic"
  | "openai"
  | "gemini"
  | "openai_compatible";

export interface ApiProfileView {
  id: string;
  name: string;
  provider: ApiProvider;
  endpoint: string;
  model: string;
  env_var_override: string | null;
  resolved_env_var: string;
  inject_to_terminal: boolean;
  is_active: boolean;
  has_key: boolean;
  masked_key: string | null;
  created_at_unix: number;
  updated_at_unix: number;
  request_count: number;
  last_used_unix: number | null;
}

export interface ApiProfileInput {
  id?: string | null;
  name: string;
  provider: ApiProvider;
  endpoint?: string | null;
  model: string;
  api_key?: string | null;
  clear_key?: boolean;
  env_var_override?: string | null;
  inject_to_terminal: boolean;
  is_active?: boolean;
}

export interface ApiTestResult {
  ok: boolean;
  status_code: number | null;
  latency_ms: number;
  message: string;
  model_checked: string;
}

export type ChatRole = "system" | "user" | "assistant";

export interface ChatMessagePayload {
  role: ChatRole;
  content: string;
}

export interface CustomChatRequest {
  request_id: string;
  profile_id: string | null;
  model_override: string | null;
  system_prompt: string | null;
  messages: ChatMessagePayload[];
  max_tokens: number | null;
  temperature: number | null;
}

export type CustomChatEvent =
  | {
      type: "started";
      request_id: string;
      model: string;
      provider: ApiProvider;
    }
  | {
      type: "delta";
      request_id: string;
      text: string;
    }
  | {
      type: "done";
      request_id: string;
      full_text: string;
      cancelled: boolean;
    }
  | {
      type: "error";
      request_id: string;
      message: string;
    };

export interface CustomChatResponse {
  request_id: string;
  content: string;
  model: string;
  cancelled: boolean;
}

export interface CustomChatMessage {
  id: string;
  role: "user" | "assistant";
  content: string;
  rawInput?: string;
  timestamp: number;
  model?: string;
  provider?: ApiProvider;
  isStreaming?: boolean;
  cancelled?: boolean;
  error?: string;
  contextTags?: string[];
}

export interface SlashCommandDef {
  command: string;
  label: string;
  description: string;
  systemHint: string;
  autoIncludeDiff?: boolean;
  autoIncludeActiveFile?: boolean;
}

export const SLASH_COMMANDS: SlashCommandDef[] = [
  {
    command: "/plan",
    label: "Plan Implementation",
    description: "Design an architecture and step-by-step plan before editing",
    systemHint:
      "Produce a concise, structured engineering implementation plan with files to change, interface contracts, edge cases, and verification steps.",
    autoIncludeActiveFile: true,
  },
  {
    command: "/review",
    label: "Code Review",
    description: "Audit code for bugs, security risks, and performance issues",
    systemHint:
      "Perform a thorough senior-level code review focusing on correctness, security, edge cases, memory/CPU efficiency, and concrete fixes.",
    autoIncludeActiveFile: true,
  },
  {
    command: "/diff",
    label: "Inspect Git Diff",
    description: "Summarize and review current uncommitted git changes",
    systemHint:
      "Analyze the attached git diff, summarize key changes, identify potential regressions or missing tests, and suggest improvements.",
    autoIncludeDiff: true,
  },
  {
    command: "/fix",
    label: "Diagnose & Fix",
    description: "Find root causes and propose minimal, clean fixes",
    systemHint:
      "Diagnose the root cause and provide minimal, production-ready code fixes with shell commands if verification is needed.",
    autoIncludeActiveFile: true,
  },
  {
    command: "/test",
    label: "Generate Tests",
    description: "Write targeted unit and regression tests",
    systemHint:
      "Write clean, isolated unit tests covering normal behavior, boundary conditions, and failure paths matching the project's test framework.",
    autoIncludeActiveFile: true,
  },
  {
    command: "/commit",
    label: "Draft Commit",
    description: "Generate a conventional commit message from git diff",
    systemHint:
      "Draft a concise Conventional Commits title and bulleted body accurately summarizing the attached git diff.",
    autoIncludeDiff: true,
  },
];

export const PROVIDER_META: Record<
  ApiProvider,
  {
    label: string;
    defaultEndpoint: string;
    defaultModel: string;
    defaultEnvVar: string;
    modelSuggestions: string[];
  }
> = {
  anthropic: {
    label: "Anthropic",
    defaultEndpoint: "https://api.anthropic.com",
    defaultModel: "claude-sonnet-4-20250514",
    defaultEnvVar: "ANTHROPIC_API_KEY",
    modelSuggestions: [
      "claude-sonnet-4-20250514",
      "claude-opus-4-20250514",
      "claude-3-7-sonnet-latest",
      "claude-3-5-haiku-latest",
    ],
  },
  openai: {
    label: "OpenAI",
    defaultEndpoint: "https://api.openai.com",
    defaultModel: "gpt-4o",
    defaultEnvVar: "OPENAI_API_KEY",
    modelSuggestions: ["gpt-4o", "gpt-4.1", "o3-mini", "gpt-4o-mini"],
  },
  gemini: {
    label: "Google Gemini",
    defaultEndpoint: "https://generativelanguage.googleapis.com",
    defaultModel: "gemini-2.5-flash",
    defaultEnvVar: "GEMINI_API_KEY",
    modelSuggestions: [
      "gemini-2.5-flash",
      "gemini-2.5-pro",
      "gemini-2.0-flash",
    ],
  },
  openai_compatible: {
    label: "OpenAI-Compatible",
    defaultEndpoint: "http://127.0.0.1:11434/v1",
    defaultModel: "qwen2.5-coder:14b",
    defaultEnvVar: "OPENAI_API_KEY",
    modelSuggestions: [
      "qwen2.5-coder:14b",
      "deepseek-coder-v2",
      "llama3.2",
      "gpt-4o-mini",
    ],
  },
};
