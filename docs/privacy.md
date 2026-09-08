# Privacy

SystemAtlas is local-first. It does not require an account and does not send inventory, telemetry, diagnostics, or reports to a remote service.

The shipped interface does not fetch remote fonts, scripts, images, or stylesheets. It remains usable offline after installation.

## Local data

The application stores settings and metric history in a local SQLite database managed by the application. History retention is configurable. Deleting application data removes locally retained history and settings.

## Sensitive fields

System snapshots can contain hostnames, usernames, executable paths, IP addresses, network identifiers, and hardware serial information. These fields are useful locally but may be sensitive in a shared report.

Report export supports redaction for JSON, Markdown, and CSV. Redaction is enabled by default. Verify an export before sharing it, particularly if redaction has been disabled.

## Optional behavior

Local notifications and process control are opt-in. SystemAtlas does not enable invasive monitoring or process actions without a user setting and, for actions, an explicit confirmation.
