# Development

## Requirements

- Rust stable (1.88 or newer)
- Node.js 20 or newer and pnpm 10
- Tauri 2 Linux prerequisites when developing on Linux

On Debian/Ubuntu Linux, install the native prerequisites:

```bash
sudo apt-get update
sudo apt-get install -y pkg-config libgtk-3-dev libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev
```

## Run

```bash
pnpm install
pnpm tauri dev
```

The core and CLI can be exercised without a desktop webview:

```bash
cargo test -p systematlas-core -p systematlas-cli
cargo run -p systematlas-cli -- snapshot
```

## Validate

```bash
pnpm build
cargo fmt --all -- --check
cargo test --workspace
```

`cargo test --workspace` includes Tauri and therefore requires the desktop prerequisites. Use the core/CLI command above for headless development.

## Desktop behavior

The desktop build creates a system-tray icon with quick actions for opening SystemAtlas, pausing or resuming collection, opening diagnostics, and quitting. When “Minimize to tray” is enabled, closing the main window hides it instead of stopping the collector. The setting can be disabled from Settings.

## Conventions

Keep OS-specific behavior behind `crates/systematlas-core/src/platform`. Preserve the versioned, camelCase DTO contract shared with `src/types/system.ts`. Add focused tests for collectors, serialization, privacy behavior, and diagnostic rules.
