//! SystemAtlas core engine: collectors, diagnostics, history, and reports.
//!
//! This crate is independent of Tauri so it can be tested and reused from a CLI
//! without GTK/WebKit present.

pub mod app;
pub mod collectors;
pub mod diagnostics;
pub mod errors;
pub mod fixtures;
pub mod models;
pub mod platform;
pub mod plugins;
pub mod privacy;
pub mod providers;
pub mod reports;
pub mod storage;
pub mod utils;

pub use app::{Atlas, OverviewBundleV1};
pub use errors::{AppError, AppResult};
pub use models::*;

/// Application display name.
pub const APP_NAME: &str = "SystemAtlas";

/// Short tagline.
pub const APP_TAGLINE: &str = "Know your machine.";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schema_version_is_one() {
        assert_eq!(SCHEMA_VERSION, 1);
    }

    #[test]
    fn metric_status_thresholds() {
        assert_eq!(MetricStatus::from_percent(10.0), MetricStatus::Ok);
        assert_eq!(MetricStatus::from_percent(72.0), MetricStatus::Elevated);
        assert_eq!(MetricStatus::from_percent(86.0), MetricStatus::High);
        assert_eq!(MetricStatus::from_percent(96.0), MetricStatus::Critical);
    }

    #[test]
    fn percent_helper() {
        assert_eq!(percent(50, 100), 50.0);
        assert_eq!(percent(1, 0), 0.0);
    }
}
