// Copyright (c) 2026 christianvanin
// Modified in 2026 by Utkarsh (AeroCode, GPL-3.0-only)

import { create } from "zustand";

const STORAGE_KEY_OPEN = "terax:antigravity:sidepanel:open";
const STORAGE_KEY_WIDTH = "terax:antigravity:sidepanel:width";

export const MIN_ANTIGRAVITY_PANEL_WIDTH = 350;
export const MAX_ANTIGRAVITY_PANEL_WIDTH = 480;
export const DEFAULT_ANTIGRAVITY_PANEL_WIDTH = 350;

export type RightPanelMode = "closed" | "antigravity" | "artifact";

export interface SideArtifact {
  path: string;
  title: string;
  line?: number;
  viewMode: "rendered" | "raw";
}

export interface OpenArtifactInput {
  path: string;
  title?: string;
  line?: number;
  viewMode?: "rendered" | "raw";
}

let antigravityTabCloser: (() => void) | null = null;

export function registerAntigravityTabCloser(closer: (() => void) | null): void {
  antigravityTabCloser = closer;
}

function notifyAntigravitySidePanelOpened(): void {
  try {
    antigravityTabCloser?.();
  } catch {}
  if (typeof window !== "undefined") {
    try {
      window.dispatchEvent(new CustomEvent("aerocode:antigravity-sidepanel-opened"));
    } catch {}
  }
}

function persistSidePanelOpen(isAntigravityOpen: boolean): void {
  if (typeof window === "undefined") return;
  try {
    localStorage.setItem(STORAGE_KEY_OPEN, String(isAntigravityOpen));
  } catch {}
}

function deriveArtifactTitle(path: string, explicitTitle?: string): string {
  const trimmed = explicitTitle?.trim();
  if (trimmed) return trimmed;
  const base = path.split(/[\\/]/).filter(Boolean).pop();
  return base || "Artifact";
}

function isMarkdownFile(path: string): boolean {
  return /\.(md|markdown)$/i.test(path.trim());
}

export function clampAntigravityWidth(width: number): number {
  if (!Number.isFinite(width)) return DEFAULT_ANTIGRAVITY_PANEL_WIDTH;
  return Math.min(
    MAX_ANTIGRAVITY_PANEL_WIDTH,
    Math.max(MIN_ANTIGRAVITY_PANEL_WIDTH, Math.round(width)),
  );
}

interface AntigravityState {
  isOpen: boolean;
  rightPanelMode: RightPanelMode;
  artifact: SideArtifact | null;
  width: number;
  setOpen: (isOpen: boolean) => void;
  toggle: () => void;
  toggleSidePanel: () => void;
  openSidePanel: () => void;
  closeSidePanel: () => void;
  closeSidePanelIfAntigravity: () => void;
  openArtifactInSidePanel: (artifact: OpenArtifactInput) => void;
  setArtifactViewMode: (mode: "rendered" | "raw") => void;
  setWidth: (width: number) => void;
}

const getInitialMode = (): RightPanelMode => {
  if (typeof window === "undefined") return "closed";
  try {
    return localStorage.getItem(STORAGE_KEY_OPEN) === "true"
      ? "antigravity"
      : "closed";
  } catch {
    return "closed";
  }
};

const getInitialWidth = (): number => {
  if (typeof window === "undefined") return DEFAULT_ANTIGRAVITY_PANEL_WIDTH;
  try {
    const val = Number(localStorage.getItem(STORAGE_KEY_WIDTH));
    return val >= MIN_ANTIGRAVITY_PANEL_WIDTH && val <= MAX_ANTIGRAVITY_PANEL_WIDTH
      ? val
      : DEFAULT_ANTIGRAVITY_PANEL_WIDTH;
  } catch {
    return DEFAULT_ANTIGRAVITY_PANEL_WIDTH;
  }
};

const initialMode = getInitialMode();

export const useAntigravityStore = create<AntigravityState>((set, get) => ({
  isOpen: initialMode !== "closed",
  rightPanelMode: initialMode,
  artifact: null,
  width: getInitialWidth(),

  setOpen: (isOpen) => {
    if (isOpen) {
      get().openSidePanel();
    } else {
      get().closeSidePanel();
    }
  },

  toggle: () => {
    get().toggleSidePanel();
  },

  toggleSidePanel: () => {
    const { rightPanelMode } = get();
    if (rightPanelMode === "antigravity") {
      get().closeSidePanel();
    } else {
      get().openSidePanel();
    }
  },

  openSidePanel: () => {
    notifyAntigravitySidePanelOpened();
    persistSidePanelOpen(true);
    set({ rightPanelMode: "antigravity", isOpen: true });
  },

  closeSidePanel: () => {
    persistSidePanelOpen(false);
    set({ rightPanelMode: "closed", isOpen: false });
  },

  closeSidePanelIfAntigravity: () => {
    if (get().rightPanelMode !== "antigravity") return;
    persistSidePanelOpen(false);
    set({ rightPanelMode: "closed", isOpen: false });
  },

  openArtifactInSidePanel: (input) => {
    const title = deriveArtifactTitle(input.path, input.title);
    const viewMode =
      input.viewMode ?? (isMarkdownFile(input.path) ? "rendered" : "raw");
    persistSidePanelOpen(false);
    set({
      rightPanelMode: "artifact",
      isOpen: true,
      artifact: {
        path: input.path,
        title,
        line: input.line,
        viewMode,
      },
    });
  },

  setArtifactViewMode: (mode) => {
    const current = get().artifact;
    if (!current) return;
    set({
      artifact: {
        ...current,
        viewMode: mode,
      },
    });
  },

  setWidth: (rawWidth) => {
    if (rawWidth < MIN_ANTIGRAVITY_PANEL_WIDTH) return;
    const width = clampAntigravityWidth(rawWidth);
    if (typeof window !== "undefined") {
      try {
        localStorage.setItem(STORAGE_KEY_WIDTH, String(width));
      } catch {}
    }
    set({ width });
  },
}));

/**
 * Called when the center Antigravity main tab opens or mounts.
 * Enforces mutual exclusion: closes the right Antigravity side panel while
 * preserving an open artifact side panel.
 */
export function openAntigravityTabHook(): void {
  useAntigravityStore.getState().closeSidePanelIfAntigravity();
}

export function openSidePanel(): void {
  useAntigravityStore.getState().openSidePanel();
}

export function closeSidePanel(): void {
  useAntigravityStore.getState().closeSidePanel();
}

export function toggleSidePanel(): void {
  useAntigravityStore.getState().toggleSidePanel();
}

export function openArtifactInSidePanel(artifact: OpenArtifactInput): void {
  useAntigravityStore.getState().openArtifactInSidePanel(artifact);
}

export function setArtifactViewMode(mode: "rendered" | "raw"): void {
  useAntigravityStore.getState().setArtifactViewMode(mode);
}
