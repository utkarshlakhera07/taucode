<div align="center">
  <img src="docs/assets/images/logo.png" alt="AeroCode" width="92" height="92" />
  <h1>AeroCode</h1>
  <p>
    Ultra-lightweight, dark-first <strong>Tauri 2 + Rust + Monaco</strong> IDE — engineered for minimal RAM, CPU, GPU, and heat on 4 GB RAM Windows 10 x64 and Intel Mac (<code>x86_64</code>, macOS 12+), with an Android Remote Companion app.
  </p>
  <p>
    <a href="https://github.com/utkarshlakhera07/taucode/releases">Downloads (Releases)</a>
    ·
    <a href="https://github.com/utkarshlakhera07/taucode/actions/workflows/build-windows.yml">Windows CI</a>
    ·
    <a href="https://github.com/utkarshlakhera07/taucode/actions/workflows/build-macos-intel.yml">Intel Mac CI</a>
    ·
    <a href="https://github.com/utkarshlakhera07/taucode/actions/workflows/build-android.yml">Android CI</a>
    ·
    <a href="https://github.com/christianvanin/taucode">Upstream TauCode</a>
    ·
    <a href="docs/README.md">Documentation</a>
    ·
    <a href="LICENSE">GPL-3.0 License</a>
  </p>
</div>

<p align="center">
  <img src="docs/assets/images/image.png" alt="AeroCode workspace preview" width="100%" />
</p>

## What AeroCode delivers (vs. upstream TauCode)

AeroCode is a GPL-3.0-only fork of [christianvanin/taucode](https://github.com/christianvanin/taucode) (originally forked from [crynta/terax-ai](https://github.com/crynta/terax-ai)), preserving full upstream attribution while delivering:

- **Obsidian Dark-First UI, Typography & Native Zoom (`BASE_ZOOM = 1.0`)** — High-contrast obsidian surfaces (`#0d0d0f` / `#121215` / `#16161a`), 14 selectable crisp UI and code fonts, adjustable chat font size, native WebView zoom (`Ctrl/Cmd` + `+`/`-`/`0`) working seamlessly across both the IDE shell and the Antigravity iframe without double-zooming, automatic prevention of duplicate Antigravity views, and side-panel opening for chat artifacts/plans (e.g. `implementation_plan.md`).
- **Single Shared Permanent Native Browser** — One shared persistent native WebView2/WebKit browser window (`aerocode-browser`) with its own `browser-profile` directory isolated from Antigravity's `--app_data_dir=antigravity`, keeping web/Gmail sessions signed in across Antigravity sign-outs and releasing renderer RAM when closed.
- **Custom API (BYOK) Keychain Manager, Direct Chat & Terminal Injection** — Store Anthropic, OpenAI, OpenAI-compatible, and Gemini profiles securely in OS Keychain / Credential Manager (zero plaintext keys in JSON or logs), use them in an integrated **Custom Chat** workspace tab with slash commands (`/plan`, `/review`, `/diff`, `/fix`, `/test`, `/commit`), or inject env vars (`ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `GEMINI_API_KEY`, plus WSL `WSLENV`) directly into integrated PTY terminals.
- **Claude Code & Codex Workflows + Official Updates** — Built-in `claude-code-workflow` and `codex-autonomous-task` skills, in-app app & Antigravity CLI update checks targeting `utkarshlakhera07/taucode`, and a non-destructive upstream PR sync workflow from `christianvanin/taucode`.
- **Ultra-Lightweight Low-RAM / Low-Heat Mode** — Lazy-loaded heavy viewers (`pdfjs-dist`, `three`, `svgedit`), DOM terminal renderer + 1,000-line scrollback option, capped LSP memory budgets, `low-gpu` WebView2 flag toggle, backend auto-sleep timer, and live `RuntimeStatsPill` (`Trim RAM`, `Stop Backend`, Win32/macOS `vm_stat`/Linux `/proc/meminfo` stats).
- **Cross-Platform CI & Android Remote Companion** — Automated GitHub Actions builds for **Windows x64** (`.exe`/`.msi`), **Intel Mac `x86_64`** (`.dmg`/`.app`, `minimumSystemVersion: "12.0"` for MacBook Pro 2019 / Mac mini 2014), and the **Android Remote Companion** APK (`.apk`, remote desktop control + BYOK chat over authenticated local/LAN bridge).
- **ToS & License Safe by Design** — Zero unauthorized Google OAuth token pooling, quota-bypass reverse proxies, cookie hijacking, or automated multi-account rotation, and 100% GPL-3.0-only clean-room implementation.

> **Install notes (unsigned CI builds):**
> - **Windows:** SmartScreen warning → **More info → Run anyway**.
> - **Intel Mac (`x86_64`, macOS 12+):** Drag `AeroCode.app` to Applications, then if macOS says it cannot be verified run: `xattr -cr /Applications/AeroCode.app`
> - **Android:** Install the `android-companion` APK from Releases and scan/enter the pairing URI from **Settings → Remote Companion**.

## Why AeroCode

Electron-based IDEs bundle a full Chromium instance per app, which slows down cold startup and keeps memory high. On Windows with an open workspace, the official Antigravity IDE sits around **1.58 GB private memory (~2.24 GB working set)** across 14 processes. AeroCode runs on [Tauri 2](https://tauri.app) and a native Rust backend (`WebView2` on Windows, `WebKit` on macOS and Linux) — it starts up noticeably faster, uses **~62 MB** for the Rust core, and cuts memory consumption roughly in half, with additional Low-RAM and Low-GPU controls tailored for 4 GB RAM laptops and older Intel Macs.

Forked from [christianvanin/taucode](https://github.com/christianvanin/taucode) (originally [crynta/terax-ai](https://github.com/crynta/terax-ai)).

---

## What is included

**Monaco Editor & Language Servers**
- Monaco Editor 0.56 wired to a native Rust LSP bridge (`src-tauri/src/modules/lsp`): diagnostics, autocomplete, hover types, go-to-definition, references, rename (`F2`), code actions, and formatting.
- Built-in LSP manager in Settings with one-click downloads for `rust-analyzer`, `ruff`, `zls`, `clangd`, `lua-language-server`, and npm-based servers (`typescript-language-server`, `pyright`, `vscode-langservers-extracted`, `yaml-language-server`, `bash-language-server`, `intelephense`, `svelte-language-server`, `vue-language-server`) across Windows, macOS (`x86_64` and Apple Silicon), and Linux (`x86_64` and `aarch64`), plus system `PATH` detection for `gopls`, `ruby-lsp`, and `sourcekit-lsp`.
- External formatter integration (`prettier`, `biome`, `rustfmt`).

**Spaces, Multi-Pane Layout & WSL (Windows)**
- **Spaces** keep independent sets of open tabs, split layouts, and workspace roots in one window.
- Recursive horizontal and vertical pane splitting and dockable side panels (including side-panel artifact preview).
- **First-class WSL support on Windows**: list installed distros, open workspaces directly inside a WSL distro, browse/search/grep files over `\\wsl.localhost`, run Git commands via `wsl.exe`, launch PTY terminals in your WSL login shell with secure `WSLENV` BYOK injection, and map paths automatically for the Antigravity runtime.

**Integrated PTY Terminal & Custom API (BYOK)**
- Backed by `portable-pty` in Rust and `xterm.js` in the frontend, supporting multiple concurrent shells and split terminal tabs.
- OS Keychain BYOK profile manager (`secrets.rs`) powering both in-app Custom API Chat and terminal env-var injection.

**Single Shared Permanent Native Browser**
- Uses OS WebView2/WebKit with a dedicated persistent `browser-profile` directory so logins remain signed in across Antigravity restarts while freeing renderer RAM when closed.

**Android Remote Companion**
- Native Kotlin + Jetpack Compose (`minSdk 26`, `targetSdk 35`) remote companion app connecting over an authenticated Bearer token bridge to monitor RAM, trim memory, stop/manage the backend, browse workspace files, interact with terminals, and chat via desktop relay or direct mobile BYOK.

**Built-in Viewers, Git & Sandboxed Extensions**
- **Source Control & Git Graph**: visual commit history, branch navigation, and side-by-side diffs.
- **Viewers**: Markdown with KaTeX math, SVG, lazy-loaded PDF, localhost web preview, and an interactive 3D inspector for `.gltf`, `.glb`, and `.obj` models.
- **Sandboxed Extensions**: Extensions declared via `taucode-extension.json` run inside sandboxed iframes over typed IPC.

---

## Build from source

### Prerequisites

- **Rust** (stable): [rustup.rs](https://rustup.rs)
- **Node.js** >= 22 and **pnpm** (`npm install -g pnpm`)
- **Android Companion (optional)**: JDK 17 + Android SDK 35 + Gradle
- **Platform dependencies**:
  - **Windows**: Microsoft Visual C++ Build Tools (and WebView2, preinstalled on Windows 10/11)
  - **macOS**: Xcode Command Line Tools (`xcode-select --install`)
  - **Linux (Debian/Ubuntu)**:
    ```bash
    sudo apt-get install -y libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf libgtk-3-dev libsoup-3.0-dev
    ```

### Run in development

```bash
git clone https://github.com/utkarshlakhera07/taucode.git
cd taucode
pnpm install
pnpm dev
```

### Typecheck, test & build

```bash
pnpm check-types
pnpm test
cargo test --manifest-path src-tauri/Cargo.toml

# Production bundle & OS installer (.exe/.msi, .dmg, .deb/.AppImage)
pnpm build
pnpm tauri build
```

Installers are output to `src-tauri/target/release/bundle/`.

---

## Project layout

```text
src/
├── app/                # Main shell, layout, and window chrome
├── modules/
│   ├── editor/         # Monaco editor, document lifecycle, LSP adapter
│   ├── lsp/            # LSP client, transport, session manager, presets
│   ├── terminal/       # xterm.js terminal UI
│   ├── spaces/         # Multi-workspace spaces and state
│   ├── antigravity/    # AI side panel, side-panel artifacts, runtime bridge
│   ├── browser/        # Single shared permanent native browser controls
│   ├── custom-chat/    # Direct BYOK Custom API chat & slash workflows
│   ├── source-control/ # Git status, staging, diffs
│   ├── git-history/    # Commit graph and branch viewer
│   ├── model3d/        # .gltf / .glb / .obj 3D viewer
│   └── extensions/     # Extension host and IPC
└── settings/           # Settings window (General, Editor, AI, API Keys, Companion, Extensions, LSP, Runners)

src-tauri/src/
├── modules/
│   ├── lsp/            # Process spawning, framing, RSS watchdog, downloader
│   ├── pty/            # portable-pty sessions & BYOK env injection
│   ├── fs/             # Filesystem & WSL bridge
│   ├── git/            # Git CLI wrappers
│   ├── browser.rs      # Single shared permanent native browser WebviewWindow
│   ├── api_profiles.rs # OS Keychain BYOK profile manager
│   ├── custom_chat.rs  # Streaming SSE client for Anthropic/OpenAI/Gemini
│   ├── companion_server.rs # Authenticated local/LAN companion HTTP bridge
│   ├── runtime_stats.rs # Cross-platform RAM/CPU & brain stats
│   └── antigravity.rs  # Isolated AI runtime lifecycle + zoom/style bridge
└── lib.rs              # Tauri command registration & legacy data migration

android-companion/      # Kotlin + Jetpack Compose Android Remote Companion app
builtin-skills/         # Embedded Claude Code & Codex workflow skills
docs/                   # Architecture notes and extension specs
```

---

## Documentation

- [Architecture Overview](docs/README.md)
- [LSP and Editor Bridge](docs/architecture/lsp-and-editor.md)
- [Spaces and Terminal](docs/architecture/spaces-and-terminal.md)
- [Extension System](docs/extensions/README.md) · [Manifest Reference](docs/extensions/manifest-reference.md)
- [Licensing & Third-Party Notices](docs/licensing.md)

---

## License

This project is licensed under the [GNU General Public License v3.0 (GPLv3)](LICENSE).

- **Open Source Use:** You are free to use, modify, and distribute this project under the terms of the GPLv3. Any distributed derivative work must also be released under the GPLv3 with full source code.
- **Commercial / Proprietary Licensing:** Commercial or proprietary licenses to monetize this project outside the terms of the GPLv3 are **not currently granted**.

### Third-Party Notices
This project is a derivative work based on [christianvanin/taucode](https://github.com/christianvanin/taucode) and original code by **Crynta**, licensed under the Apache License, Version 2.0. See [LICENSE-CRYNTA.txt](LICENSE-CRYNTA.txt) for the full upstream license and copyright notice.
