use serde::{Deserialize, Serialize};

use super::common::{Availability, CapabilityStatus, SCHEMA_VERSION};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ProcessInfoV1 {
    pub pid: u32,
    pub parent_pid: Availability<u32>,
    pub name: String,
    pub exe_path: Availability<String>,
    pub user: Availability<String>,
    pub cpu_percent: f32,
    pub memory_bytes: u64,
    pub virtual_memory_bytes: u64,
    pub disk_read_bytes: u64,
    pub disk_write_bytes: u64,
    pub status: String,
    pub start_time_unix: u64,
    pub command: Availability<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ProcessSnapshotV1 {
    pub schema_version: u32,
    pub collected_at: i64,
    pub processes: Vec<ProcessInfoV1>,
    pub count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ProcessAction {
    Terminate,
    Kill,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ServiceInfoV1 {
    pub id: String,
    pub name: String,
    pub display_name: String,
    pub status: String,
    pub startup: Availability<String>,
    pub pid: Availability<u32>,
    pub executable: Availability<String>,
    pub description: Availability<String>,
    pub failed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ServiceSnapshotV1 {
    pub schema_version: u32,
    pub collected_at: i64,
    pub services: Vec<ServiceInfoV1>,
    pub failed_count: usize,
    pub capability: CapabilityStatus,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum SocketProtocol {
    Tcp,
    Udp,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum AddressScope {
    Localhost,
    Lan,
    Public,
    Unspecified,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SocketInfoV1 {
    pub protocol: SocketProtocol,
    pub local_address: String,
    pub local_port: u16,
    pub remote_address: String,
    pub remote_port: u16,
    pub state: String,
    pub pid: Availability<u32>,
    pub process: Availability<String>,
    pub executable: Availability<String>,
    pub scope: AddressScope,
    pub listening: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PortSnapshotV1 {
    pub schema_version: u32,
    pub collected_at: i64,
    pub sockets: Vec<SocketInfoV1>,
    pub listening_count: usize,
    pub established_count: usize,
    pub capability: CapabilityStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum SoftwareCategory {
    Language,
    PackageManager,
    Database,
    Container,
    Virtualization,
    CloudCli,
    Editor,
    Vcs,
    Browser,
    Runtime,
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SoftwareInfoV1 {
    pub id: String,
    pub name: String,
    pub category: SoftwareCategory,
    pub version: Availability<String>,
    pub path: Availability<String>,
    pub status: String,
    pub source: String,
    pub notes: Availability<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SoftwareSnapshotV1 {
    pub schema_version: u32,
    pub collected_at: i64,
    pub tools: Vec<SoftwareInfoV1>,
}

impl Default for ProcessSnapshotV1 {
    fn default() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            collected_at: 0,
            processes: vec![],
            count: 0,
        }
    }
}

impl Default for ServiceSnapshotV1 {
    fn default() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            collected_at: 0,
            services: vec![],
            failed_count: 0,
            capability: CapabilityStatus::unsupported("services", "Services", "Not collected yet"),
        }
    }
}

impl Default for PortSnapshotV1 {
    fn default() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            collected_at: 0,
            sockets: vec![],
            listening_count: 0,
            established_count: 0,
            capability: CapabilityStatus::unsupported("ports", "Ports", "Not collected yet"),
        }
    }
}

impl Default for SoftwareSnapshotV1 {
    fn default() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            collected_at: 0,
            tools: vec![],
        }
    }
}
