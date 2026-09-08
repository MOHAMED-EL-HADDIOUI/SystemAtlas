# AGENTS.md — SystemAtlas

Local-first Tauri 2 desktop app: React 19 + Vite 8 frontend (`src/`) on typed Tauri commands, Rust backend in `crates/systematlas-core`, thin bridge in `src-tauri`, reusable CLI in `crates/systematlas-cli`. No cloud/telemetry; history in local SQLite.

## Structure — where code goes

- `crates/systematlas-core/src/` — all collection, diagnostics, reports, storage, DTOs (`models/`). Tauri-independent by design; testable headless.
- `crates/systematlas-core/src/platform/{linux,macos,windows}.rs` — all OS-specific behavior goes here, behind `platform/mod.rs`. Never scatter `cfg(target_os)` elsewhere.
- `src-tauri/src/lib.rs` — thin command/event bridge only (`get_*`, `refresh_snapshot`, `export_report`, `control_process`). No business logic.
- `src/types/system.ts` ↔ core `models/` — versioned camelCase V1 DTO contract. Change both sides together.
- `src/services/atlas.ts` — sole frontend data layer (`invoke` + `metrics://fast|snapshot|overview`, `navigation://open` events). Views must not poll independently; backend emits one overview stream per normal tick.
- `crates/systematlas-cli/` — desktop-independent entry for validation.

## Commands

```bash
pnpm install
pnpm tauri dev        # fixed port 1420 (strictPort); Vite ignores src-tauri/
pnpm test             # vitest run, jsdom, src/**/*.test.{ts,tsx}
pnpm build            # tsc (strict, noUnusedLocals/Params, include: src/ only) && vite build
cargo test -p systematlas-core -p systematlas-cli   # headless-safe validation
cargo run -p systematlas-cli -- snapshot
cargo fmt --all -- --check
cargo test --workspace  # requires Tauri desktop prereqs (GTK/WebKit on Linux)
```

PR validation order per docs: `pnpm build`, `cargo fmt --all -- --check`, `cargo test --workspace` (use core/CLI-only test on headless machines).

## Conventions / gotchas

- Frontend guards Tauri with `"__TAURI_INTERNALS__" in window` and throws outside desktop; tests mock `invoke`/data (see `src/App.test.tsx`). `getSettings`/`saveSettings`/`exportReport`/`getHistory` call `invoke` unguarded — don't add unmocked invoke paths in tested components.
- Capability-first DTOs: unsupported telemetry returns `{ supported: false, reason }`, never fabricated values. Preserve this.
- Never expose arbitrary shell execution to the frontend. Process control (`control_process`) requires `confirmed: true` + opt-in setting.
- Reports are built in memory and redacted before serialization when requested — keep redaction of hostnames/users/paths/addresses/serials.
- Rust 1.88+, Node 20+, pnpm 10. Linux needs Tauri webkit/gtk prereqs (`docs/development.md`). Both `Cargo.lock` and `pnpm-lock.yaml` are committed.
- No CI workflows or lint config in repo despite eslint/prettier devDeps — `tsc` + `cargo fmt --check` are the enforced gates.
