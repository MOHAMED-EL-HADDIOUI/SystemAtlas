# Platform support

SystemAtlas targets Windows, macOS, and Linux. The normalized UI remains the same across platforms, while individual metrics are capability-dependent.

| Area                                       | Cross-platform baseline      | Platform-specific enhancement       |
| ------------------------------------------ | ---------------------------- | ----------------------------------- |
| OS, CPU, memory, disks, processes, network | `sysinfo`                    | Native inventory where available    |
| Services                                   | Structured capability status | Linux system service inspection     |
| Ports                                      | Structured capability status | Linux `/proc` socket inspection     |
| GPU, sensors, battery                      | Structured capability status | Native tools/files where supported  |
| DNS and routes                             | Structured capability status | Linux resolver and route inspection |

Unavailable data is reported with an explanation; SystemAtlas does not substitute fake values. Some metrics need OS permission or hardware drivers, especially temperatures, SMART data, GPU utilization, and service ownership.
