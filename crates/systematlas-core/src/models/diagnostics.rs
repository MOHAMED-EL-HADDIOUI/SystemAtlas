use serde::{Deserialize, Serialize};

use super::common::{Confidence, Severity, SCHEMA_VERSION};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticResultV1 {
    pub id: String,
    pub category: String,
    pub severity: Severity,
    pub title: String,
    pub description: String,
    pub evidence: String,
    pub recommendation: String,
    pub confidence: Confidence,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticReportV1 {
    pub schema_version: u32,
    pub collected_at: i64,
    pub results: Vec<DiagnosticResultV1>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct HealthCategoryV1 {
    pub id: String,
    pub name: String,
    pub score: u8,
    pub reasons: Vec<String>,
    pub evidence: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct HealthScoreV1 {
    pub schema_version: u32,
    pub collected_at: i64,
    pub overall: u8,
    pub categories: Vec<HealthCategoryV1>,
    pub summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum SystemEventKind {
    ServiceStarted,
    ServiceStopped,
    ServiceFailed,
    PortAppeared,
    PortDisappeared,
    CpuSpike,
    MemoryPressure,
    NetworkInterfaceChanged,
    DiskPressure,
    BatteryStateChange,
    ResourceAnomaly,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SystemEventV1 {
    pub id: String,
    pub collected_at: i64,
    pub kind: SystemEventKind,
    pub title: String,
    pub detail: String,
    pub severity: Severity,
    pub category: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct HistoryPointV1 {
    pub ts: i64,
    pub cpu_percent: f32,
    pub memory_percent: f32,
    pub swap_percent: f32,
    pub gpu_percent: Option<f32>,
    pub disk_percent: Option<f32>,
    pub net_rx_bps: f64,
    pub net_tx_bps: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct HistoryQueryV1 {
    pub range: HistoryRange,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum HistoryRange {
    Hours24,
    Days7,
    Days30,
    Days90,
}

impl HistoryRange {
    pub fn duration_millis(self) -> i64 {
        match self {
            Self::Hours24 => 24 * 60 * 60 * 1000,
            Self::Days7 => 7 * 24 * 60 * 60 * 1000,
            Self::Days30 => 30 * 24 * 60 * 60 * 1000,
            Self::Days90 => 90 * 24 * 60 * 60 * 1000,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MonitorHealthV1 {
    pub schema_version: u32,
    pub collected_at: i64,
    pub app_cpu_percent: AvailabilityF32,
    pub app_memory_bytes: u64,
    pub database_bytes: AvailabilityU64,
    pub last_fast_collection: Option<i64>,
    pub last_normal_collection: Option<i64>,
    pub last_slow_collection: Option<i64>,
    pub collector_errors: Vec<String>,
    pub disabled_collectors: Vec<String>,
    pub paused: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AvailabilityF32 {
    pub available: bool,
    pub value: Option<f32>,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AvailabilityU64 {
    pub available: bool,
    pub value: Option<u64>,
    pub reason: Option<String>,
}

impl Default for DiagnosticReportV1 {
    fn default() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            collected_at: 0,
            results: vec![],
        }
    }
}
