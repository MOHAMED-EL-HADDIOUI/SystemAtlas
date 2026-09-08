use std::time::Duration;

use crate::models::*;
use crate::providers::PlatformServiceProvider;
use crate::utils::run_command;

pub struct OsServiceProvider;

impl PlatformServiceProvider for OsServiceProvider {
    fn collect(&self) -> ServiceSnapshotV1 {
        #[cfg(target_os = "linux")]
        {
            return collect_systemd();
        }
        #[cfg(not(target_os = "linux"))]
        {
            ServiceSnapshotV1 {
                schema_version: SCHEMA_VERSION,
                collected_at: now_millis(),
                services: vec![],
                failed_count: 0,
                capability: CapabilityStatus::unsupported(
                    "services",
                    "Services",
                    "Service enumeration is implemented for systemd on Linux in v1.",
                ),
            }
        }
    }
}

#[cfg(target_os = "linux")]
fn collect_systemd() -> ServiceSnapshotV1 {
    let Some(text) = run_command(
        "systemctl",
        &[
            "list-units",
            "--type=service",
            "--all",
            "--no-pager",
            "--plain",
            "--no-legend",
        ],
        Duration::from_secs(4),
    ) else {
        return ServiceSnapshotV1 {
            schema_version: SCHEMA_VERSION,
            collected_at: now_millis(),
            services: vec![],
            failed_count: 0,
            capability: CapabilityStatus::unsupported(
                "services",
                "Services",
                "systemctl is not available",
            ),
        };
    };

    let mut services = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() < 4 {
            continue;
        }
        let name = cols[0].trim_end_matches(".service").to_string();
        let active = cols.get(2).copied().unwrap_or("unknown");
        let sub = cols.get(3).copied().unwrap_or("");
        let description = if cols.len() > 4 {
            Availability::some(cols[4..].join(" "))
        } else {
            Availability::none("No description")
        };
        let failed = active.eq_ignore_ascii_case("failed") || sub.eq_ignore_ascii_case("failed");
        services.push(ServiceInfoV1 {
            id: cols[0].to_string(),
            name: name.clone(),
            display_name: name,
            status: format!("{active}/{sub}"),
            startup: Availability::none("Enablement not collected in list-units"),
            pid: Availability::none("PID not in list-units output"),
            executable: Availability::none("Executable not in list-units output"),
            description,
            failed,
        });
    }
    let failed_count = services.iter().filter(|s| s.failed).count();
    ServiceSnapshotV1 {
        schema_version: SCHEMA_VERSION,
        collected_at: now_millis(),
        services,
        failed_count,
        capability: CapabilityStatus::supported("services", "Services"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn services_collect_never_panics() {
        let snapshot = OsServiceProvider.collect();
        assert_eq!(snapshot.schema_version, SCHEMA_VERSION);
    }
}
