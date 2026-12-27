---
version: 1.0.0
name: claude-code-workflow
folder: Built-in
description: >-
  Structured Claude Code-style engineering workflow for AeroCode: plan-first
  codebase exploration, surgical minimal edits, strict test-before-report
  verification, and BYOK/integrated-terminal workflows. Use when tackling
  multi-file refactors, unfamiliar modules, or precision bug fixes.
---

# Claude Code Workflow

Disciplined, plan-first software engineering workflow designed for low-overhead,
high-accuracy execution inside AeroCode.

---

## Core Principles

1. **Explore Before Editing**
   - Read target files, their direct callers, and type definitions before writing code.
   - Never assume symbol names, file paths, or configuration keys—verify them on disk.
   - Summarize the defect root cause or integration boundary in 2–3 sentences before editing.

2. **Plan-First Execution**
   - Draft a concrete step-by-step plan listing:
     - Files to inspect and modify
     - Public interface / IPC / store contracts to preserve
     - Verification commands to run after edits
   - Keep scope tightly bounded to the requested change; avoid unrelated cleanups.

3. **Surgical Edits**
   - Prefer small, localized edits over full-file rewrites.
   - Preserve existing code style, license headers (`GPL-3.0-only`), and backward-compatible exports.
   - Fix root causes across sibling paths rather than patching a single symptom.

4. **BYOK & Integrated Terminal Workflows**
   - Store API keys exclusively in AeroCode's OS Keychain manager (`Settings -> API Keys / BYOK`), never in `.env` files, JSON configs, or logs.
   - When using CLI coding agents (such as `claude` or `codex`) in AeroCode's integrated terminal, enable **Inject to Terminal** on the active BYOK profile so credentials are injected safely into the PTY environment at spawn time.
   - Use AeroCode's Custom API Chat tab for direct `/plan`, `/review`, `/diff`, `/fix`, `/test`, and `/commit` workflows without leaving the IDE.

5. **Test-Before-Report Discipline**
   - Run the relevant typecheck, lint, unit tests, and build checks after your final edit:
     - Frontend: `pnpm check-types`, `pnpm lint`, `pnpm test`
     - Rust backend: `cargo test --manifest-path src-tauri/Cargo.toml`
   - Never claim a check passed unless you observed its actual exit code and output.
   - Report exact modified file paths, exported symbols, and observed command results.
