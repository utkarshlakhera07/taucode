// Copyright (c) 2026 utkarshlakhera07
// Licensed under the GNU GPLv3 (see LICENSE).

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Switch } from "@/components/ui/switch";
import {
  Copy01Icon,
  Refresh01Icon,
  Tick02Icon,
} from "@hugeicons/core-free-icons";
import { HugeiconsIcon } from "@hugeicons/react";
import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useState } from "react";
import { SectionHeader } from "../components/SectionHeader";

interface CompanionStatus {
  running: boolean;
  allow_lan: boolean;
  port: number;
  bind_address: string;
  host_ip: string;
  has_token: boolean;
}

export function CompanionSection() {
  const [status, setStatus] = useState<CompanionStatus | null>(null);
  const [allowLan, setAllowLan] = useState(false);
  const [pairingUri, setPairingUri] = useState<string>("");
  const [copied, setCopied] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const load = useCallback(async () => {
    try {
      const s = await invoke<CompanionStatus>("companion_status");
      setStatus(s);
      setAllowLan(s.allow_lan);
      setError(null);
      if (s.running) {
        const uri = await invoke<string>("companion_get_pairing_uri");
        setPairingUri(uri);
      }
    } catch (err) {
      setError(String(err));
    }
  }, []);

  useEffect(() => {
    void load();
  }, [load]);

  const handleStart = async () => {
    setBusy(true);
    setError(null);
    try {
      const s = await invoke<CompanionStatus>("companion_start", {
        allowLan,
        port: status?.port ?? null,
      });
      setStatus(s);
      const uri = await invoke<string>("companion_get_pairing_uri");
      setPairingUri(uri);
    } catch (err) {
      setError(String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleStop = async () => {
    setBusy(true);
    setError(null);
    try {
      const s = await invoke<CompanionStatus>("companion_stop");
      setStatus(s);
      setPairingUri("");
    } catch (err) {
      setError(String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleRegen = async () => {
    setBusy(true);
    setError(null);
    try {
      const s = await invoke<CompanionStatus>("companion_regenerate_token");
      setStatus(s);
      if (s.running) {
        const uri = await invoke<string>("companion_get_pairing_uri");
        setPairingUri(uri);
      }
    } catch (err) {
      setError(String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleCopy = async () => {
    if (!pairingUri) return;
    await navigator.clipboard.writeText(pairingUri);
    setCopied(true);
    window.setTimeout(() => setCopied(false), 1800);
  };

  return (
    <div className="flex flex-col gap-6">
      <SectionHeader
        title="Android Remote Companion"
        description="Pair the AeroCode Android companion APK over your local Wi-Fi using a 256-bit Bearer token stored in OS Keychain."
      />

      <div className="space-y-4 rounded-xl border border-border/70 bg-card/60 p-4">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-2">
            <span className="text-xs font-semibold text-foreground">
              Companion Server
            </span>
            <Badge variant={status?.running ? "secondary" : "outline"} className="text-[10px]">
              {status?.running ? "Running" : "Stopped"}
            </Badge>
          </div>
          <div className="flex items-center gap-2">
            {status?.running ? (
              <Button
                type="button"
                variant="outline"
                size="sm"
                className="h-8 text-xs text-destructive"
                onClick={() => void handleStop()}
                disabled={busy}
              >
                Stop Server
              </Button>
            ) : (
              <Button
                type="button"
                size="sm"
                className="h-8 text-xs"
                onClick={() => void handleStart()}
                disabled={busy}
              >
                Start Server
              </Button>
            )}
          </div>
        </div>

        <div className="flex items-center justify-between gap-3 border-t border-border/50 pt-3">
          <div>
            <div className="text-xs font-medium text-foreground">
              Allow LAN connections
            </div>
            <div className="text-[11px] text-muted-foreground">
              Off = localhost only (`127.0.0.1`). Turn on to pair from your Android phone on the same Wi-Fi.
            </div>
          </div>
          <Switch
            checked={allowLan}
            onCheckedChange={setAllowLan}
            disabled={status?.running || busy}
          />
        </div>

        {status?.running ? (
          <div className="space-y-2 border-t border-border/50 pt-3">
            <div className="text-[11px] text-muted-foreground">
              Address: <span className="font-mono text-foreground">{status.bind_address}</span> · LAN IP:{" "}
              <span className="font-mono text-foreground">{status.host_ip}</span>
            </div>
            <div className="flex items-center gap-2">
              <Input
                readOnly
                value={pairingUri}
                className="h-8 flex-1 font-mono text-[11px]"
              />
              <Button
                type="button"
                variant="outline"
                size="sm"
                className="h-8 gap-1 text-xs"
                onClick={() => void handleCopy()}
              >
                <HugeiconsIcon
                  icon={copied ? Tick02Icon : Copy01Icon}
                  size={12}
                  strokeWidth={2}
                />
                {copied ? "Copied" : "Copy"}
              </Button>
              <Button
                type="button"
                variant="ghost"
                size="icon"
                className="size-8"
                onClick={() => void handleRegen()}
                disabled={busy}
                title="Regenerate pairing token"
              >
                <HugeiconsIcon icon={Refresh01Icon} size={13} strokeWidth={1.9} />
              </Button>
            </div>
          </div>
        ) : null}

        {error ? (
          <div className="text-[11px] text-destructive">{error}</div>
        ) : null}
      </div>
    </div>
  );
}
