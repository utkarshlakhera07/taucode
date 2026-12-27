// Copyright 2026 Crynta
// Modified in 2026 by christianvanin
// Modified in 2026 by utkarshlakhera07 (AeroCode)

import { usePreferencesStore } from "@/modules/settings/preferences";
import { setZoomLevel } from "@/modules/settings/store";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { useCallback, useEffect, useRef } from "react";

export const ZOOM_STEP = 0.1;
export const MIN_ZOOM = 0.6;
export const MAX_ZOOM = 2.0;
export const BASE_ZOOM = 1.0;
export const ZOOM_PRESETS = [0.8, 0.9, 1.0, 1.1, 1.25, 1.5] as const;
const CSS_VAR = "--app-zoom";

export function clampZoom(z: number): number {
  if (!Number.isFinite(z)) return 1.0;
  const rounded = Math.round(z * 100) / 100;
  return Math.max(MIN_ZOOM, Math.min(MAX_ZOOM, rounded));
}

export function isNativeWebviewZoomActive(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

function applyCssZoom(z: number): void {
  if (typeof document === "undefined" || !document.documentElement) return;
  const effectiveZoom = Math.round(z * BASE_ZOOM * 1000) / 1000;
  document.documentElement.style.setProperty(CSS_VAR, String(effectiveZoom));
}

function applyToDom(z: number): void {
  const clamped = clampZoom(z);
  if (isNativeWebviewZoomActive()) {
    if (typeof document !== "undefined" && document.documentElement) {
      // Keep CSS zoom at 1 so native WebView zoom never double-scales.
      document.documentElement.style.setProperty(CSS_VAR, "1");
    }
    try {
      void getCurrentWebview()
        .setZoom(clamped)
        .catch(() => {
          applyCssZoom(clamped);
        });
    } catch {
      applyCssZoom(clamped);
    }
    return;
  }
  applyCssZoom(clamped);
}

export function useZoom() {
  const zoomLevel = usePreferencesStore((s) => s.zoomLevel);
  const hydrated = usePreferencesStore((s) => s.hydrated);
  const lastAppliedRef = useRef<number | null>(null);

  useEffect(() => {
    if (!hydrated) return;
    const clamped = clampZoom(zoomLevel);
    if (lastAppliedRef.current === clamped) return;
    lastAppliedRef.current = clamped;
    applyToDom(clamped);
  }, [hydrated, zoomLevel]);

  const zoomIn = useCallback(() => {
    const current = clampZoom(usePreferencesStore.getState().zoomLevel);
    const next = clampZoom(current + ZOOM_STEP);
    if (next !== current) void setZoomLevel(next);
  }, []);

  const zoomOut = useCallback(() => {
    const current = clampZoom(usePreferencesStore.getState().zoomLevel);
    const next = clampZoom(current - ZOOM_STEP);
    if (next !== current) void setZoomLevel(next);
  }, []);

  const zoomReset = useCallback(() => {
    if (usePreferencesStore.getState().zoomLevel !== 1.0) {
      void setZoomLevel(1.0);
    }
  }, []);

  return { zoomIn, zoomOut, zoomReset };
}
