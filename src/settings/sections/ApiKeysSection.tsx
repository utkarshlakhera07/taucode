// Copyright (c) 2026 utkarshlakhera07
// Licensed under the GNU GPLv3 (see LICENSE).

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { Switch } from "@/components/ui/switch";
import { CustomChatPane } from "@/modules/custom-chat";
import {
  type ApiProfileInput,
  type ApiProfileView,
  type ApiProvider,
  type ApiTestResult,
  PROVIDER_META,
} from "@/modules/custom-chat/types";
import {
  CheckmarkCircle01Icon,
  Delete02Icon,
  PlusSignIcon,
  Refresh01Icon,
} from "@hugeicons/core-free-icons";
import { HugeiconsIcon } from "@hugeicons/react";
import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useState } from "react";
import { SectionHeader } from "../components/SectionHeader";

const PROVIDERS: ApiProvider[] = [
  "gemini",
  "anthropic",
  "openai",
  "openai_compatible",
];

function emptyDraft(provider: ApiProvider = "gemini"): ApiProfileInput {
  const meta = PROVIDER_META[provider];
  return {
    id: null,
    name: "",
    provider,
    endpoint: meta.defaultEndpoint,
    model: meta.defaultModel,
    api_key: "",
    env_var_override: "",
    inject_to_terminal: true,
    is_active: false,
  };
}

export function ApiKeysSection() {
  const [view, setView] = useState<"profiles" | "chat">("profiles");
  const [profiles, setProfiles] = useState<ApiProfileView[]>([]);
  const [draft, setDraft] = useState<ApiProfileInput>(() => emptyDraft("gemini"));
  const [busy, setBusy] = useState(false);
  const [statusMsg, setStatusMsg] = useState<{ ok: boolean; text: string } | null>(
    null,
  );
  const [testResults, setTestResults] = useState<Record<string, ApiTestResult>>({});

  const load = useCallback(async () => {
    try {
      const list = await invoke<ApiProfileView[]>("api_profiles_list");
      setProfiles(list);
    } catch (err) {
      setStatusMsg({ ok: false, text: String(err) });
    }
  }, []);

  useEffect(() => {
    void load();
  }, [load]);

  const handleSave = async () => {
    if (!draft.name.trim() || !draft.model.trim()) {
      setStatusMsg({ ok: false, text: "Profile name and model are required." });
      return;
    }
    setBusy(true);
    setStatusMsg(null);
    try {
      await invoke<ApiProfileView>("api_profiles_upsert", {
        input: {
          ...draft,
          name: draft.name.trim(),
          model: draft.model.trim(),
          endpoint: draft.endpoint?.trim() || null,
          api_key: draft.api_key?.trim() || null,
          env_var_override: draft.env_var_override?.trim() || null,
        },
      });
      setDraft(emptyDraft(draft.provider));
      setStatusMsg({
        ok: true,
        text: "Saved securely in OS Keychain (Credential Manager / Keychain).",
      });
      await load();
    } catch (err) {
      setStatusMsg({ ok: false, text: String(err) });
    } finally {
      setBusy(false);
    }
  };

  const handleDelete = async (id: string) => {
    setBusy(true);
    try {
      await invoke("api_profiles_delete", { id });
      await load();
    } catch (err) {
      setStatusMsg({ ok: false, text: String(err) });
    } finally {
      setBusy(false);
    }
  };

  const handleActivate = async (id: string) => {
    setBusy(true);
    try {
      const next = await invoke<ApiProfileView[]>("api_profiles_set_active", {
        id,
      });
      setProfiles(next);
    } catch (err) {
      setStatusMsg({ ok: false, text: String(err) });
    } finally {
      setBusy(false);
    }
  };

  const handleTest = async (id: string) => {
    setBusy(true);
    try {
      const res = await invoke<ApiTestResult>("api_profiles_test", { id });
      setTestResults((prev) => ({ ...prev, [id]: res }));
    } catch (err) {
      setTestResults((prev) => ({
        ...prev,
        [id]: {
          ok: false,
          status_code: null,
          latency_ms: 0,
          message: String(err),
          model_checked: "",
        },
      }));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="flex flex-col gap-6">
      <SectionHeader
        title="Custom API & BYOK Keys"
        description="Connect multiple Gemini, Anthropic, OpenAI, or OpenAI-compatible API keys (Claude Code-style). Keys are stored in your OS Keychain — never plaintext JSON."
      />

      <div className="inline-flex w-fit items-center rounded-lg border border-border/70 bg-card/60 p-0.5 text-xs">
        <button
          type="button"
          onClick={() => setView("profiles")}
          className={`rounded-md px-3 py-1 transition-colors cursor-pointer ${
            view === "profiles"
              ? "bg-accent font-medium text-foreground"
              : "text-muted-foreground hover:text-foreground"
          }`}
        >
          API Profiles ({profiles.length})
        </button>
        <button
          type="button"
          onClick={() => setView("chat")}
          className={`rounded-md px-3 py-1 transition-colors cursor-pointer ${
            view === "chat"
              ? "bg-accent font-medium text-foreground"
              : "text-muted-foreground hover:text-foreground"
          }`}
        >
          BYOK Chat
        </button>
      </div>

      {view === "chat" ? (
        <div className="h-[560px] overflow-hidden rounded-xl border border-border/70">
          <CustomChatPane onOpenApiSettings={() => setView("profiles")} />
        </div>
      ) : (
        <>

      {/* Add / Edit Form */}
      <div className="space-y-3 rounded-xl border border-border/70 bg-card/60 p-4">
        <div className="text-xs font-semibold text-foreground">
          {draft.id ? "Edit API Profile" : "Add API Profile"}
        </div>

        <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
          <div className="space-y-1">
            <label className="text-[11px] text-muted-foreground">Label</label>
            <Input
              value={draft.name}
              onChange={(e) => setDraft({ ...draft, name: e.target.value })}
              placeholder="e.g. Gemini Personal, Claude Work"
              className="h-8 text-xs"
            />
          </div>
          <div className="space-y-1">
            <label className="text-[11px] text-muted-foreground">Provider</label>
            <Select
              value={draft.provider}
              onValueChange={(v) => {
                const p = v as ApiProvider;
                const meta = PROVIDER_META[p];
                setDraft({
                  ...draft,
                  provider: p,
                  endpoint: meta.defaultEndpoint,
                  model: meta.defaultModel,
                });
              }}
            >
              <SelectTrigger className="h-8 text-xs">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                {PROVIDERS.map((p) => (
                  <SelectItem key={p} value={p} className="text-xs">
                    {PROVIDER_META[p].label}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </div>
          <div className="space-y-1">
            <label className="text-[11px] text-muted-foreground">Base URL / Endpoint</label>
            <Input
              value={draft.endpoint ?? ""}
              onChange={(e) => setDraft({ ...draft, endpoint: e.target.value })}
              placeholder={PROVIDER_META[draft.provider].defaultEndpoint}
              className="h-8 font-mono text-xs"
            />
          </div>
          <div className="space-y-1">
            <label className="text-[11px] text-muted-foreground">Model</label>
            <Input
              value={draft.model}
              onChange={(e) => setDraft({ ...draft, model: e.target.value })}
              placeholder={PROVIDER_META[draft.provider].defaultModel}
              className="h-8 font-mono text-xs"
            />
          </div>
          <div className="space-y-1">
            <label className="text-[11px] text-muted-foreground">
              API Key {draft.id ? "(leave blank to keep saved key)" : ""}
            </label>
            <Input
              type="password"
              value={draft.api_key ?? ""}
              onChange={(e) => setDraft({ ...draft, api_key: e.target.value })}
              placeholder="Paste API key..."
              className="h-8 font-mono text-xs"
            />
          </div>
          <div className="space-y-1">
            <label className="text-[11px] text-muted-foreground">
              Terminal Env Var (optional override)
            </label>
            <Input
              value={draft.env_var_override ?? ""}
              onChange={(e) =>
                setDraft({ ...draft, env_var_override: e.target.value })
              }
              placeholder={PROVIDER_META[draft.provider].defaultEnvVar}
              className="h-8 font-mono text-xs"
            />
          </div>
        </div>

        <div className="flex flex-wrap items-center justify-between gap-3 pt-1">
          <div className="flex items-center gap-2">
            <Switch
              checked={draft.inject_to_terminal}
              onCheckedChange={(v) =>
                setDraft({ ...draft, inject_to_terminal: v })
              }
            />
            <span className="text-[11px] text-muted-foreground">
              Inject active key into new integrated terminal sessions
            </span>
          </div>
          <div className="flex items-center gap-2">
            {draft.id ? (
              <Button
                type="button"
                variant="ghost"
                size="sm"
                className="h-8 text-xs"
                onClick={() => setDraft(emptyDraft(draft.provider))}
              >
                Cancel
              </Button>
            ) : null}
            <Button
              type="button"
              size="sm"
              className="h-8 gap-1.5 text-xs"
              onClick={() => void handleSave()}
              disabled={busy}
            >
              <HugeiconsIcon icon={PlusSignIcon} size={13} strokeWidth={2} />
              {draft.id ? "Update Profile" : "Save Profile"}
            </Button>
          </div>
        </div>

        {statusMsg ? (
          <div
            className={`text-[11px] ${
              statusMsg.ok ? "text-emerald-500" : "text-destructive"
            }`}
          >
            {statusMsg.text}
          </div>
        ) : null}
      </div>

      {/* Saved Profiles */}
      <div className="space-y-2.5">
        <div className="flex items-center justify-between">
          <span className="text-[11px] font-medium text-muted-foreground">
            Saved Profiles ({profiles.length})
          </span>
          <Button
            type="button"
            variant="ghost"
            size="sm"
            className="h-7 gap-1 text-[11px]"
            onClick={() => void load()}
          >
            <HugeiconsIcon icon={Refresh01Icon} size={12} strokeWidth={1.9} />
            Refresh
          </Button>
        </div>

        {profiles.length === 0 ? (
          <div className="rounded-xl border border-dashed border-border/60 p-6 text-center text-xs text-muted-foreground">
            No custom API profiles added yet. Add a Gemini, Anthropic, OpenAI, or
            local Ollama key above.
          </div>
        ) : (
          profiles.map((p) => {
            const test = testResults[p.id];
            return (
              <div
                key={p.id}
                className="flex flex-col gap-2 rounded-xl border border-border/70 bg-card/50 p-3.5"
              >
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <div className="flex min-w-0 items-center gap-2">
                    <span className="truncate text-xs font-semibold text-foreground">
                      {p.name}
                    </span>
                    <Badge variant="secondary" className="h-4 px-1.5 text-[10px]">
                      {PROVIDER_META[p.provider].label}
                    </Badge>
                    {p.is_active ? (
                      <Badge className="h-4 gap-0.5 px-1.5 text-[10px]">
                        <HugeiconsIcon
                          icon={CheckmarkCircle01Icon}
                          size={10}
                          strokeWidth={2}
                        />
                        Active
                      </Badge>
                    ) : null}
                  </div>
                  <div className="flex items-center gap-1.5">
                    {!p.is_active ? (
                      <Button
                        type="button"
                        variant="outline"
                        size="sm"
                        className="h-7 text-[11px]"
                        onClick={() => void handleActivate(p.id)}
                        disabled={busy}
                      >
                        Set Active
                      </Button>
                    ) : null}
                    <Button
                      type="button"
                      variant="outline"
                      size="sm"
                      className="h-7 text-[11px]"
                      onClick={() => void handleTest(p.id)}
                      disabled={busy}
                    >
                      Test Key
                    </Button>
                    <Button
                      type="button"
                      variant="ghost"
                      size="icon"
                      className="size-7 text-destructive hover:text-destructive"
                      onClick={() => void handleDelete(p.id)}
                      disabled={busy}
                      title="Delete profile"
                    >
                      <HugeiconsIcon icon={Delete02Icon} size={13} strokeWidth={1.9} />
                    </Button>
                  </div>
                </div>
                <div className="flex flex-wrap gap-x-4 gap-y-1 font-mono text-[10.5px] text-muted-foreground">
                  <span>{p.model}</span>
                  <span>{p.endpoint}</span>
                  <span>Key: {p.masked_key ?? "(none)"}</span>
                  <span>Env: {p.resolved_env_var}</span>
                </div>
                {test ? (
                  <div
                    className={`text-[11px] ${
                      test.ok ? "text-emerald-500" : "text-destructive"
                    }`}
                  >
                    {test.ok ? "OK" : "Failed"} · {test.latency_ms}ms · {test.message}
                  </div>
                ) : null}
              </div>
            );
          })
        )}
      </div>
        </>
      )}
    </div>
  );
}
