# Architecture

SystemAtlas is a local-first Tauri 2 desktop application. The React frontend renders typed system data supplied by the Rust backend; it does not execute shell commands or access system files directly.

## Components

```text
React UI ── typed Tauri commands/events ──> systematlas-core
                                             ├─ collectors
                                             ├─ platform providers
                                             ├─ diagnostics and health scoring
                                             ├─ privacy/report export
                                             └─ SQLite history/settings
```

`systematlas-core` is reusable by the desktop application and the `systematlas` CLI. It owns collection cadence, normalized DTOs, persistence, diagnostics, report generation, and capability reporting. `src-tauri` is intentionally a thin command/event bridge.

## Data flow

Fast CPU, memory, and network telemetry is collected on the configured fast cadence. Hardware and process inventory use a normal cadence; slower collectors cover software, services, and ports. The backend emits a single overview stream after a normal collection. This avoids independent polling loops in each view.

The database stores locally aggregated history and settings. Reports are produced in memory from normalized snapshots and are redacted before serialization when requested.

## Design decisions

- Local-only by default: no telemetry, account, cloud service, or network upload is required.
- Capability-first DTOs: unsupported data has an explicit reason instead of fabricated values.
- Least privilege: the frontend only has typed Tauri commands; process control requires an explicit confirmation and opt-in setting.
- Portable baseline: `sysinfo` supplies cross-platform data, with isolated platform modules for additional OS-specific behavior.
