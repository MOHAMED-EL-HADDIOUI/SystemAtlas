<div align="center">

<img src="public/logo.svg" alt="SystemAtlas logo" width="128" />

# SystemAtlas

### *Know your machine.*

A **local-first** desktop app for system inventory, live monitoring, diagnostics and privacy-conscious reporting.
No account. No telemetry. No cloud. Just your computer, understood.

[![Tauri 2](https://img.shields.io/badge/Tauri-2-24C8DB?style=for-the-badge&logo=tauri)](https://v2.tauri.app)
[![React 19](https://img.shields.io/badge/React-19-61DAFB?style=for-the-badge&logo=react)](https://react.dev)
[![Rust](https://img.shields.io/badge/Rust-1.88-CE422B?style=for-the-badge&logo=rust)](https://www.rust-lang.org)
[![License](https://img.shields.io/badge/License-Apache--2.0-green?style=for-the-badge)](LICENSE)
[![Platform](https://img.shields.io/badge/Windows_%7C_Linux_%7C_macOS-supported-blue?style=for-the-badge)](docs/platforms.md)

[✨ Features](#-features) •
[🚀 Quick start](#-quick-start) •
[🧱 Architecture](#-architecture) •
[📚 Docs](#-docs) •
[👤 Author](#-author)

</div>

---

## ✨ Features

| | |
|---|---|
| 📊 **Live telemetry** | CPU, memory, disks, network, GPU, battery & sensors — on a fast cadence |
| 🗂️ **Full inventory** | Processes, services, ports, installed software & dev tools |
| 🩺 **Explainable diagnostics** | Health scores, events and rule-based insights that tell you *why* |
| 🕰️ **Local history** | SQLite-backed metric history with 24h / 7d / 30d / 90d views |
| 🧾 **Redacted reports** | JSON, Markdown & CSV exports with hostnames, users, paths & serials stripped |
| 🖥️ **Tray-first desktop** | System-tray icon, minimize-to-tray, pause/resume collection |
| 🛠️ **Reusable core + CLI** | Headless `systematlas-cli` for scripting and validation |

## 🚀 Quick start

**Prerequisites:** Rust 1.88+ · Node.js 20+ · pnpm 10
*(Linux also needs the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/))*

```bash
pnpm install
pnpm tauri dev        # desktop app (Vite on :1420 + Rust backend)
```

**Headless / without a desktop:**

```bash
cargo run -p systematlas-cli -- snapshot
cargo test -p systematlas-core -p systematlas-cli
```

**Validate before a PR:**

```bash
pnpm build && pnpm test
cargo fmt --all -- --check
cargo test --workspace
```

## 🧱 Architecture

```text
React UI ── typed Tauri commands / events ──▶ systematlas-core
                                                 ├─ collectors & platform providers
                                                 ├─ diagnostics & health scoring
                                                 ├─ privacy / report export
                                                 └─ SQLite history & settings
```

- `crates/systematlas-core` — all logic, Tauri-independent and headless-testable
- `src-tauri` — thin command/event bridge only, no business logic
- `crates/systematlas-cli` — desktop-independent entry point
- `src/types/system.ts` ↔ core `models/` — versioned camelCase **V1 DTO contract**

> Details: [docs/architecture.md](docs/architecture.md) · [docs/development.md](docs/development.md)

## 📚 Docs

| Doc | What |
|---|---|
| [Architecture](docs/architecture.md) | Components, data flow, design decisions |
| [Development](docs/development.md) | Setup, commands, validation |
| [Platforms](docs/platforms.md) | OS support matrix |
| [Diagnostics](docs/diagnostics.md) | Rules & health scoring |
| [Privacy](docs/privacy.md) | Local-first guarantees & redaction |
| [Security](docs/security.md) | Threat model |
| [Plugin system](docs/plugin-system.md) | Extension architecture |

## 🔒 Privacy & security

SystemAtlas stores history in a **local SQLite database** and never uploads anything.
Exports redact hostnames, usernames, paths, IP addresses and serial numbers on request.
See [SECURITY.md](SECURITY.md) to report a vulnerability — **never in a public issue**.

## 🤝 Contributing

Issues and focused PRs are welcome — see [CONTRIBUTING.md](CONTRIBUTING.md).
Please run `cargo fmt --check`, `cargo test --workspace` and `pnpm build` before opening a PR.

## 👤 Author

**Mohamed El Haddioui**

[![LinkedIn](https://img.shields.io/badge/LinkedIn-Connect-0A66C2?style=for-the-badge&logo=linkedin)](https://www.linkedin.com/in/mohamed-el-haddioui-ba8ba8170/)
[![Email](https://img.shields.io/badge/Email-Contact-EA4335?style=for-the-badge&logo=gmail)](mailto:mohamedelhaddioui99@gmail.com)
[![Portfolio](https://img.shields.io/badge/Portfolio-Visit-6C63FF?style=for-the-badge&logo=netlify)](https://mohamedelhaddioui.netlify.app/)

## 📄 License

Licensed under [Apache-2.0](LICENSE). Third-party notices: [LICENSES/](LICENSES/README.md).
