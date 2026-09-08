# Security

See [SECURITY.md](../SECURITY.md) for coordinated vulnerability reporting.

## Security model

- Collection runs locally in the Rust backend.
- The webview receives only typed command results and telemetry events.
- No arbitrary command execution is exposed to the frontend.
- Process control is disabled by default and requires both a setting and confirmation.
- Export redaction is enabled by default.

When reporting an issue, include the affected platform, application version, command or event involved, reproduction steps, and impact. Do not publish exploit details in a public issue before maintainers have had a reasonable opportunity to respond.
