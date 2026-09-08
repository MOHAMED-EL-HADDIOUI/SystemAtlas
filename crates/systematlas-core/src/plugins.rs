use crate::models::CollectorCadence;

/// Internal extension point for future collectors.
///
/// Version 1 ships built-in collectors only. This trait exists so NVIDIA, Docker,
/// and similar providers can land later without rewriting the engine.
pub trait CollectorPlugin: Send + Sync {
    fn id(&self) -> &'static str;
    fn name(&self) -> &'static str;
    fn cadence(&self) -> CollectorCadence;
    fn supported(&self) -> bool {
        true
    }
}

pub struct BuiltinPlugin {
    pub id: &'static str,
    pub name: &'static str,
    pub cadence: CollectorCadence,
}

impl CollectorPlugin for BuiltinPlugin {
    fn id(&self) -> &'static str {
        self.id
    }
    fn name(&self) -> &'static str {
        self.name
    }
    fn cadence(&self) -> CollectorCadence {
        self.cadence
    }
}

pub fn builtin_plugins() -> Vec<BuiltinPlugin> {
    use CollectorCadence::*;
    vec![
        BuiltinPlugin {
            id: "cpu",
            name: "CPU",
            cadence: Fast,
        },
        BuiltinPlugin {
            id: "memory",
            name: "Memory",
            cadence: Fast,
        },
        BuiltinPlugin {
            id: "network",
            name: "Network",
            cadence: Fast,
        },
        BuiltinPlugin {
            id: "disks",
            name: "Storage",
            cadence: Normal,
        },
        BuiltinPlugin {
            id: "processes",
            name: "Processes",
            cadence: Normal,
        },
        BuiltinPlugin {
            id: "gpu",
            name: "GPU",
            cadence: Normal,
        },
        BuiltinPlugin {
            id: "sensors",
            name: "Sensors",
            cadence: Normal,
        },
        BuiltinPlugin {
            id: "battery",
            name: "Battery",
            cadence: Normal,
        },
        BuiltinPlugin {
            id: "services",
            name: "Services",
            cadence: Slow,
        },
        BuiltinPlugin {
            id: "ports",
            name: "Ports",
            cadence: Slow,
        },
        BuiltinPlugin {
            id: "software",
            name: "Software",
            cadence: Slow,
        },
    ]
}
