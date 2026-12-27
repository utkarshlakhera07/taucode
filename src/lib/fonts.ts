// Copyright 2026 Crynta
// Modified in 2026 by christianvanin
// Modified in 2026 by utkarshlakhera07 (AeroCode)

const NERD_FONT_CANDIDATES = [
  "JetBrainsMono Nerd Font",
  "JetBrainsMono Nerd Font Mono",
  "JetBrainsMonoNL Nerd Font",
  "FiraCode Nerd Font",
  "FiraCode Nerd Font Mono",
  "MesloLGS NF",
  "MesloLGM Nerd Font",
  "Hack Nerd Font",
  "Hack Nerd Font Mono",
  "CaskaydiaCove Nerd Font",
  "CaskaydiaMono Nerd Font",
  "Iosevka Nerd Font",
  "Iosevka Term Nerd Font",
  "SauceCodePro Nerd Font",
  "Hasklug Nerd Font",
];

const FALLBACK_CHAIN = '"JetBrains Mono", SFMono-Regular, Menlo, monospace';
const UI_FALLBACK_CHAIN =
  '"Inter Variable", -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif';

export interface FontPreset {
  id: string;
  label: string;
  stack: string;
  kind: "ui" | "code";
}

export const UI_FONT_PRESETS: readonly FontPreset[] = [
  {
    id: "inter",
    label: "Inter Variable",
    stack: '"Inter Variable", -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif',
    kind: "ui",
  },
  {
    id: "system",
    label: "System UI",
    stack: 'system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif',
    kind: "ui",
  },
  {
    id: "segoe-var",
    label: "Segoe UI Variable",
    stack: '"Segoe UI Variable", "Segoe UI", "Inter Variable", sans-serif',
    kind: "ui",
  },
  {
    id: "sf-pro",
    label: "SF Pro",
    stack: '"SF Pro Text", "SF Pro Display", -apple-system, BlinkMacSystemFont, "Inter Variable", sans-serif',
    kind: "ui",
  },
  {
    id: "roboto",
    label: "Roboto",
    stack: '"Roboto", "Noto Sans", "Inter Variable", sans-serif',
    kind: "ui",
  },
  {
    id: "ibm-plex",
    label: "IBM Plex Sans",
    stack: '"IBM Plex Sans", "Inter Variable", system-ui, sans-serif',
    kind: "ui",
  },
  {
    id: "helvetica",
    label: "Helvetica Neue",
    stack: '"Helvetica Neue", Helvetica, Arial, "Inter Variable", sans-serif',
    kind: "ui",
  },
] as const;

export const CODE_FONT_PRESETS: readonly FontPreset[] = [
  {
    id: "jetbrains-mono",
    label: "JetBrains Mono",
    stack: '"JetBrains Mono", SFMono-Regular, Menlo, monospace',
    kind: "code",
  },
  {
    id: "cascadia-code",
    label: "Cascadia Code",
    stack: '"Cascadia Code", "Cascadia Mono", "JetBrains Mono", Consolas, monospace',
    kind: "code",
  },
  {
    id: "fira-code",
    label: "Fira Code",
    stack: '"Fira Code", "JetBrains Mono", Menlo, monospace',
    kind: "code",
  },
  {
    id: "sf-mono",
    label: "SF Mono",
    stack: '"SF Mono", SFMono-Regular, Menlo, "JetBrains Mono", monospace',
    kind: "code",
  },
  {
    id: "consolas",
    label: "Consolas",
    stack: 'Consolas, "Cascadia Mono", "JetBrains Mono", monospace',
    kind: "code",
  },
  {
    id: "menlo",
    label: "Menlo",
    stack: 'Menlo, Monaco, "JetBrains Mono", monospace',
    kind: "code",
  },
  {
    id: "iosevka",
    label: "Iosevka",
    stack: '"Iosevka", "Iosevka Term", "JetBrains Mono", monospace',
    kind: "code",
  },
] as const;

let detected: string | null = null;
let monoReady: Promise<void> | null = null;

export function ensureMonoFontsLoaded(): Promise<void> {
  if (monoReady) return monoReady;
  if (typeof document === "undefined" || !document.fonts?.load) {
    monoReady = Promise.resolve();
    return monoReady;
  }
  monoReady = Promise.allSettled([
    document.fonts.load('400 14px "JetBrains Mono"'),
    document.fonts.load('700 14px "JetBrains Mono"'),
  ]).then(() => undefined);
  return monoReady;
}

export function resolveFontFamily(userInput: string): string {
  const name = userInput.trim();
  if (!name) return detectMonoFontFamily();
  // A comma means the user gave a full stack; otherwise quote the single family.
  // Strip any quotes first so a stray quote can't produce a malformed token.
  const head = name.includes(",")
    ? name
    : `"${name.replace(/['"]/g, "")}"`;
  return `${head}, ${FALLBACK_CHAIN}`;
}

export function detectMonoFontFamily(): string {
  if (detected) return detected;
  if (typeof document === "undefined" || !document.fonts) {
    detected = FALLBACK_CHAIN;
    return detected;
  }
  for (const f of NERD_FONT_CANDIDATES) {
    try {
      if (document.fonts.check(`12px "${f}"`)) {
        detected = `"${f}", ${FALLBACK_CHAIN}`;
        return detected;
      }
    } catch {
      // Some browsers throw on invalid font shorthand; ignore.
    }
  }
  detected = FALLBACK_CHAIN;
  return detected;
}

export function applyUiFont(id?: string): string {
  const preset = UI_FONT_PRESETS.find((p) => p.id === id) ?? UI_FONT_PRESETS[0];
  const stack = preset?.stack ?? UI_FALLBACK_CHAIN;
  if (typeof document !== "undefined" && document.documentElement) {
    document.documentElement.style.setProperty("--aerocode-ui-font", stack);
  }
  return stack;
}

export function resolveCodeFontFamily(id?: string, custom?: string): string {
  const customTrimmed = custom?.trim() ?? "";
  let stack: string;
  if (customTrimmed.length > 0) {
    stack = resolveFontFamily(customTrimmed);
  } else {
    const preset =
      CODE_FONT_PRESETS.find((p) => p.id === id) ?? CODE_FONT_PRESETS[0];
    stack = preset?.stack ?? FALLBACK_CHAIN;
  }
  if (typeof document !== "undefined" && document.documentElement) {
    document.documentElement.style.setProperty("--aerocode-code-font", stack);
  }
  return stack;
}
