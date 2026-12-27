---
version: 1.0.0
name: codex-autonomous-task
folder: Built-in
description: >-
  Autonomous Codex-style execution loop for AeroCode: parallel file and symbol
  discovery, dependency mapping, and an incremental build-test-fix cycle until
  all checks pass cleanly. Use for end-to-end feature implementation or CI repair.
---

# Codex Autonomous Task

High-throughput autonomous engineering workflow optimized for fast discovery and
iterative build-test-fix verification in AeroCode.

---

## Execution Loop

1. **Parallel Discovery**
   - Batch read-only search and file-inspection calls together to map:
     - Module entry points and registries
     - Shared TypeScript types, Zustand stores, and Tauri `#[tauri::command]` bindings
     - Existing unit and integration test suites
   - Identify all cross-file dependencies before making the first edit.

2. **Incremental Implementation**
   - Implement backend/core types and unit tests first, then wire frontend stores and UI components.
   - Keep changes cohesive and self-contained; verify every new export is consumed and every IPC command matches its TypeScript `invoke(...)` signature.
   - Never commit or log secrets, tokens, or unvalidated user paths; enforce `WorkspaceRegistry` canonicalization for filesystem access.

3. **Non-Interactive Command Discipline**
   - Always pass non-interactive flags in terminal commands (`--yes`, `--no-pager`, explicit `--manifest-path`, etc.) so automated runs never hang waiting for stdin.
   - Keep output concise and check exit codes (`$LASTEXITCODE` / `$?`).

4. **Build-Test-Fix Loop**
   - Run targeted verification immediately after each logical milestone:
     - `pnpm check-types`
     - `pnpm test`
     - `cargo test --manifest-path src-tauri/Cargo.toml`
   - If a failure occurs, inspect the full diagnostic, fix the underlying class of error across all affected files, and re-run until green.
   - Deliver a concise summary listing touched files, verified symbols, and exact test outcomes.
