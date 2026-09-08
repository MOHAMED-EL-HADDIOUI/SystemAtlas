# Diagnostics and health score

Diagnostics are local, deterministic rules over the normalized snapshot. They identify conditions such as elevated CPU or memory pressure, storage pressure, failed services, exposed listeners, and battery or GPU pressure where data is available.

Each result includes a severity, explanation, evidence, recommendation, and confidence. The health score is derived from visible category scores, not a black-box model. A lower score should always be traceable to diagnostic evidence or a measured category.

Events are debounced and recorded only for meaningful state changes such as pressure thresholds, service failure, port changes, and network interface changes. This prevents ordinary metric noise from becoming an event stream.
