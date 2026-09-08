use serde::{Deserialize, Serialize};

use super::common::{
    now_millis, percent, Availability, CapabilityStatus, MetricStatus, SCHEMA_VERSION,
};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SystemInfoV1 {
    pub schema_version: u32,
    pub hostname: String,
    pub os_name: String,
    pub os_version: String,
    pub distribution: Availability<String>,
    pub kernel: String,
    pub kernel_version: String,
    pub architecture: String,
    pub desktop_environment: Availability<String>,
    pub uptime_seconds: u64,
    pub boot_time_unix: u64,
    pub motherboard: MotherboardInfoV1,
    pub bios: BiosInfoV1,
    pub product: ProductInfoV1,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MotherboardInfoV1 {
    pub name: Availability<String>,
    pub vendor: Availability<String>,
    pub version: Availability<String>,
    pub serial: Availability<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BiosInfoV1 {
    pub vendor: Availability<String>,
    pub version: Availability<String>,
    pub date: Availability<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ProductInfoV1 {
    pub name: Availability<String>,
    pub vendor: Availability<String>,
    pub version: Availability<String>,
    pub serial: Availability<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CpuCoreV1 {
    pub name: String,
    pub usage_percent: f32,
    pub frequency_mhz: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CpuSnapshotV1 {
    pub schema_version: u32,
    pub collected_at: i64,
    pub vendor: String,
    pub brand: String,
    pub architecture: String,
    pub physical_cores: Availability<u32>,
    pub logical_cores: u32,
    pub global_usage_percent: f32,
    pub frequency_mhz: u64,
    pub cores: Vec<CpuCoreV1>,
    pub load_average: Availability<LoadAverageV1>,
    pub temperature_c: Availability<f32>,
    pub status: MetricStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LoadAverageV1 {
    pub one: f64,
    pub five: f64,
    pub fifteen: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GpuDeviceV1 {
    pub id: String,
    pub vendor: String,
    pub model: String,
    pub driver: Availability<String>,
    pub vram_total_bytes: Availability<u64>,
    pub vram_used_bytes: Availability<u64>,
    pub utilization_percent: Availability<f32>,
    pub memory_utilization_percent: Availability<f32>,
    pub temperature_c: Availability<f32>,
    pub clock_mhz: Availability<u64>,
    pub power_watts: Availability<f32>,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GpuSnapshotV1 {
    pub schema_version: u32,
    pub collected_at: i64,
    pub devices: Vec<GpuDeviceV1>,
    pub capability: CapabilityStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MemorySnapshotV1 {
    pub schema_version: u32,
    pub collected_at: i64,
    pub total_bytes: u64,
    pub used_bytes: u64,
    pub available_bytes: u64,
    pub free_bytes: u64,
    pub cached_bytes: Availability<u64>,
    pub swap_total_bytes: u64,
    pub swap_used_bytes: u64,
    pub swap_free_bytes: u64,
    pub usage_percent: f32,
    pub swap_percent: f32,
    pub status: MetricStatus,
    pub top_consumers: Vec<MemoryConsumerV1>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MemoryConsumerV1 {
    pub pid: u32,
    pub name: String,
    pub memory_bytes: u64,
}

impl MemorySnapshotV1 {
    pub fn with_usage(mut self) -> Self {
        self.usage_percent = percent(self.used_bytes, self.total_bytes);
        self.swap_percent = percent(self.swap_used_bytes, self.swap_total_bytes);
        self.status = MetricStatus::from_percent(self.usage_percent);
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DiskVolumeV1 {
    pub id: String,
    pub device: String,
    pub model: Availability<String>,
    pub mount_point: String,
    pub file_system: String,
    pub kind: String,
    pub total_bytes: u64,
    pub used_bytes: u64,
    pub free_bytes: u64,
    pub usage_percent: f32,
    pub is_removable: bool,
    pub is_read_only: bool,
    pub read_bytes: Availability<u64>,
    pub write_bytes: Availability<u64>,
    pub read_ops: Availability<u64>,
    pub write_ops: Availability<u64>,
    pub read_bytes_per_sec: Availability<f64>,
    pub write_bytes_per_sec: Availability<f64>,
    pub smart: Availability<SmartInfoV1>,
    pub status: MetricStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SmartInfoV1 {
    pub healthy: Availability<bool>,
    pub temperature_c: Availability<f32>,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DiskSnapshotV1 {
    pub schema_version: u32,
    pub collected_at: i64,
    pub volumes: Vec<DiskVolumeV1>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct NetworkInterfaceV1 {
    pub name: String,
    pub kind: String,
    pub state: String,
    pub ipv4: Vec<String>,
    pub ipv6: Vec<String>,
    pub mac: Availability<String>,
    pub mtu: Availability<u64>,
    pub link_speed_mbps: Availability<u64>,
    pub received_bytes: u64,
    pub transmitted_bytes: u64,
    pub received_packets: u64,
    pub transmitted_packets: u64,
    pub receive_errors: u64,
    pub transmit_errors: u64,
    pub receive_drops: Availability<u64>,
    pub transmit_drops: Availability<u64>,
    pub rx_bytes_per_sec: f64,
    pub tx_bytes_per_sec: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct NetworkSnapshotV1 {
    pub schema_version: u32,
    pub collected_at: i64,
    pub interfaces: Vec<NetworkInterfaceV1>,
    pub aggregate_rx_bytes_per_sec: f64,
    pub aggregate_tx_bytes_per_sec: f64,
    pub default_route: Availability<String>,
    pub dns_servers: Availability<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SensorReadingV1 {
    pub id: String,
    pub label: String,
    pub kind: String,
    pub value: f32,
    pub unit: String,
    pub max: Availability<f32>,
    pub critical: Availability<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SensorSnapshotV1 {
    pub schema_version: u32,
    pub collected_at: i64,
    pub readings: Vec<SensorReadingV1>,
    pub capability: CapabilityStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BatteryInfoV1 {
    pub vendor: Availability<String>,
    pub model: Availability<String>,
    pub percent: f32,
    pub state: String,
    pub health_percent: Availability<f32>,
    pub cycle_count: Availability<u32>,
    pub voltage_v: Availability<f32>,
    pub energy_rate_w: Availability<f32>,
    pub time_to_empty_seconds: Availability<u64>,
    pub time_to_full_seconds: Availability<u64>,
    pub power_source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BatterySnapshotV1 {
    pub schema_version: u32,
    pub collected_at: i64,
    pub batteries: Vec<BatteryInfoV1>,
    pub capability: CapabilityStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FastTelemetryV1 {
    pub schema_version: u32,
    pub collected_at: i64,
    pub cpu: CpuSnapshotV1,
    pub memory: MemorySnapshotV1,
    pub network: NetworkSnapshotV1,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SystemSnapshotV1 {
    pub schema_version: u32,
    pub collected_at: i64,
    pub system: SystemInfoV1,
    pub cpu: CpuSnapshotV1,
    pub memory: MemorySnapshotV1,
    pub gpu: GpuSnapshotV1,
    pub disks: DiskSnapshotV1,
    pub network: NetworkSnapshotV1,
    pub processes: ProcessSnapshotV1,
    pub services: ServiceSnapshotV1,
    pub ports: PortSnapshotV1,
    pub sensors: SensorSnapshotV1,
    pub battery: BatterySnapshotV1,
    pub software: SoftwareSnapshotV1,
}

use super::inventory::{PortSnapshotV1, ProcessSnapshotV1, ServiceSnapshotV1, SoftwareSnapshotV1};

pub fn empty_system_info() -> SystemInfoV1 {
    SystemInfoV1 {
        schema_version: SCHEMA_VERSION,
        hostname: "unknown".into(),
        os_name: "unknown".into(),
        os_version: "unknown".into(),
        distribution: Availability::none("Not collected yet"),
        kernel: std::env::consts::OS.into(),
        kernel_version: "unknown".into(),
        architecture: std::env::consts::ARCH.into(),
        desktop_environment: Availability::none("Not collected yet"),
        uptime_seconds: 0,
        boot_time_unix: 0,
        motherboard: MotherboardInfoV1 {
            name: Availability::none("Not collected yet"),
            vendor: Availability::none("Not collected yet"),
            version: Availability::none("Not collected yet"),
            serial: Availability::none("Not collected yet"),
        },
        bios: BiosInfoV1 {
            vendor: Availability::none("Not collected yet"),
            version: Availability::none("Not collected yet"),
            date: Availability::none("Not collected yet"),
        },
        product: ProductInfoV1 {
            name: Availability::none("Not collected yet"),
            vendor: Availability::none("Not collected yet"),
            version: Availability::none("Not collected yet"),
            serial: Availability::none("Not collected yet"),
        },
    }
}

pub fn snapshot_now() -> i64 {
    now_millis()
}
