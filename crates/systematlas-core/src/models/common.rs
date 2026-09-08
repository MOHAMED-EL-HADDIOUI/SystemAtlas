use serde::{Deserialize, Serialize};

pub const SCHEMA_VERSION: u32 = 1;

/// Partial availability wrapper. Never crash because a metric is missing.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Availability<T> {
    pub available: bool,
    pub value: Option<T>,
    pub reason: Option<String>,
}

impl<T> Availability<T> {
    pub fn some(value: T) -> Self {
        Self {
            available: true,
            value: Some(value),
            reason: None,
        }
    }

    pub fn none(reason: impl Into<String>) -> Self {
        Self {
            available: false,
            value: None,
            reason: Some(reason.into()),
        }
    }

    pub fn from_option(value: Option<T>, reason: impl Into<String>) -> Self {
        match value {
            Some(v) => Self::some(v),
            None => Self::none(reason),
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum MetricStatus {
    Ok,
    Elevated,
    High,
    Critical,
    Unknown,
}

impl MetricStatus {
    pub fn from_percent(used: f32) -> Self {
        if !used.is_finite() {
            Self::Unknown
        } else if used >= 95.0 {
            Self::Critical
        } else if used >= 85.0 {
            Self::High
        } else if used >= 70.0 {
            Self::Elevated
        } else {
            Self::Ok
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Ok => "Healthy",
            Self::Elevated => "Elevated",
            Self::High => "High",
            Self::Critical => "Critical",
            Self::Unknown => "Unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Severity {
    Info,
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Confidence {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum CollectorCadence {
    Fast,
    Normal,
    Slow,
    OnDemand,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CapabilityStatus {
    pub id: String,
    pub name: String,
    pub supported: bool,
    pub reason: Option<String>,
}

impl CapabilityStatus {
    pub fn supported(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            supported: true,
            reason: None,
        }
    }

    pub fn unsupported(
        id: impl Into<String>,
        name: impl Into<String>,
        reason: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            supported: false,
            reason: Some(reason.into()),
        }
    }
}

pub fn percent(used: u64, total: u64) -> f32 {
    if total == 0 {
        0.0
    } else {
        (used as f64 / total as f64 * 100.0) as f32
    }
}

pub fn now_millis() -> i64 {
    chrono::Utc::now().timestamp_millis()
}
