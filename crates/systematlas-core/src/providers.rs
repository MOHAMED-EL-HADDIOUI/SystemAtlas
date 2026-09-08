//! Capability-oriented provider traits. Built-in collectors implement these.

use crate::models::{
    BatterySnapshotV1, GpuSnapshotV1, PortSnapshotV1, SensorSnapshotV1, ServiceSnapshotV1,
    SoftwareSnapshotV1,
};

pub trait PlatformGpuProvider {
    fn collect(&self) -> GpuSnapshotV1;
}

pub trait PlatformServiceProvider {
    fn collect(&self) -> ServiceSnapshotV1;
}

pub trait PlatformPortProvider {
    fn collect(&self) -> PortSnapshotV1;
}

pub trait PlatformBatteryProvider {
    fn collect(&self) -> BatterySnapshotV1;
}

pub trait PlatformSensorProvider {
    fn collect(&self) -> SensorSnapshotV1;
}

pub trait PlatformSoftwareProvider {
    fn collect(&self) -> SoftwareSnapshotV1;
}
