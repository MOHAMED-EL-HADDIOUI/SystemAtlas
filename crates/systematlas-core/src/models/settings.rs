use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AppSettingsV1 {
    pub schema_version: u32,
    pub theme: ThemeMode,
    pub fast_interval_ms: u64,
    pub normal_interval_ms: u64,
    pub slow_interval_ms: u64,
    pub retention: RetentionSettingsV1,
    pub privacy_mode: bool,
    pub redact_on_export: bool,
    pub notifications_enabled: bool,
    pub start_at_login: bool,
    pub minimize_to_tray: bool,
    pub allow_process_control: bool,
    pub first_run_complete: bool,
    pub paused: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ThemeMode {
    System,
    Dark,
    Light,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RetentionSettingsV1 {
    /// Raw ~1s samples, seconds.
    pub raw_seconds: u64,
    /// 10s aggregates, seconds.
    pub medium_seconds: u64,
    /// 1-minute aggregates, seconds.
    pub long_seconds: u64,
    /// Daily summaries, seconds.
    pub daily_seconds: u64,
}

impl Default for RetentionSettingsV1 {
    fn default() -> Self {
        Self {
            raw_seconds: 2 * 60 * 60,
            medium_seconds: 7 * 24 * 60 * 60,
            long_seconds: 30 * 24 * 60 * 60,
            daily_seconds: 90 * 24 * 60 * 60,
        }
    }
}

impl Default for AppSettingsV1 {
    fn default() -> Self {
        Self {
            schema_version: 1,
            theme: ThemeMode::Dark,
            fast_interval_ms: 1000,
            normal_interval_ms: 3000,
            slow_interval_ms: 45_000,
            retention: RetentionSettingsV1::default(),
            privacy_mode: false,
            redact_on_export: true,
            notifications_enabled: false,
            start_at_login: false,
            minimize_to_tray: true,
            allow_process_control: false,
            first_run_complete: false,
            paused: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ReportFormat {
    Json,
    Markdown,
    Csv,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ExportRequestV1 {
    pub format: ReportFormat,
    pub redact: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ExportResultV1 {
    pub format: ReportFormat,
    pub filename: String,
    pub content: String,
    pub redacted: bool,
}
