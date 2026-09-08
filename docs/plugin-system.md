# Plugin system

Version 1 ships only built-in collectors. The core defines `CollectorPlugin` and capability-oriented provider traits so future integrations can be added without changing the frontend contract.

Potential future providers include Docker, Kubernetes, vendor GPU telemetry, databases, and development-environment discovery. A future plugin must:

- declare a stable identifier, display name, cadence, and capability state;
- use versioned SystemAtlas DTOs instead of untyped data;
- collect locally and document any external operation;
- avoid extending the frontend’s privilege surface;
- include portable tests and platform-specific tests where applicable.

No third-party plugin loading or arbitrary native code execution is enabled in this release.
