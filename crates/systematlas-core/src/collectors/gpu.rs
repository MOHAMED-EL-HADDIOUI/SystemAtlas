use crate::models::*;
use crate::providers::PlatformGpuProvider;
use crate::utils::{first_line, run_command, which_bin};

use std::time::Duration;

pub struct BestEffortGpuProvider;

impl PlatformGpuProvider for BestEffortGpuProvider {
    fn collect(&self) -> GpuSnapshotV1 {
        let mut devices = Vec::new();
        if let Some(nvidia) = nvidia_devices() {
            devices.extend(nvidia);
        }
        if devices.is_empty() {
            devices.extend(sysfs_drm_devices());
        }
        if devices.is_empty() {
            devices.extend(lspci_devices());
        }
        let capability = if devices.is_empty() {
            CapabilityStatus::unsupported(
                "gpu",
                "GPU",
                "No GPU detected. NVIDIA metrics require nvidia-smi when present.",
            )
        } else {
            CapabilityStatus::supported("gpu", "GPU")
        };
        GpuSnapshotV1 {
            schema_version: SCHEMA_VERSION,
            collected_at: now_millis(),
            devices,
            capability,
        }
    }
}

fn nvidia_devices() -> Option<Vec<GpuDeviceV1>> {
    which_bin("nvidia-smi")?;
    let text = run_command(
        "nvidia-smi",
        &[
            "--query-gpu=index,name,driver_version,memory.total,memory.used,utilization.gpu,utilization.memory,temperature.gpu,clocks.gr,power.draw",
            "--format=csv,noheader,nounits",
        ],
        Duration::from_secs(3),
    )?;
    let mut devices = Vec::new();
    for line in text.lines() {
        let cols: Vec<&str> = line.split(',').map(str::trim).collect();
        if cols.len() < 10 {
            continue;
        }
        let vram_total = parse_mib(cols[3]);
        let vram_used = parse_mib(cols[4]);
        devices.push(GpuDeviceV1 {
            id: format!("nvidia-{}", cols[0]),
            vendor: "NVIDIA".into(),
            model: cols[1].to_string(),
            driver: Availability::some(cols[2].to_string()),
            vram_total_bytes: Availability::from_option(vram_total, "VRAM total unavailable"),
            vram_used_bytes: Availability::from_option(vram_used, "VRAM used unavailable"),
            utilization_percent: Availability::from_option(
                parse_f32(cols[5]),
                "Utilization unavailable",
            ),
            memory_utilization_percent: Availability::from_option(
                parse_f32(cols[6]),
                "Memory utilization unavailable",
            ),
            temperature_c: Availability::from_option(parse_f32(cols[7]), "Temperature unavailable"),
            clock_mhz: Availability::from_option(parse_u64(cols[8]), "Clock unavailable"),
            power_watts: Availability::from_option(parse_f32(cols[9]), "Power unavailable"),
            source: "nvidia-smi".into(),
        });
    }
    if devices.is_empty() {
        None
    } else {
        Some(devices)
    }
}

fn parse_mib(raw: &str) -> Option<u64> {
    parse_u64(raw).map(|mib| mib.saturating_mul(1024 * 1024))
}

fn parse_f32(raw: &str) -> Option<f32> {
    let raw = raw.trim();
    if raw.is_empty() || raw == "[N/A]" || raw == "N/A" {
        None
    } else {
        raw.parse().ok()
    }
}

fn parse_u64(raw: &str) -> Option<u64> {
    let raw = raw.trim();
    if raw.is_empty() || raw == "[N/A]" || raw == "N/A" {
        None
    } else {
        raw.parse().ok()
    }
}

fn sysfs_drm_devices() -> Vec<GpuDeviceV1> {
    let mut devices = Vec::new();
    let Ok(entries) = std::fs::read_dir("/sys/class/drm") else {
        return devices;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.starts_with("card") || name.contains('-') {
            continue;
        }
        let path = entry.path().join("device");
        let vendor = crate::utils::read_trimmed(path.join("vendor"));
        let device = crate::utils::read_trimmed(path.join("device"));
        if vendor.is_none() && device.is_none() {
            continue;
        }
        devices.push(GpuDeviceV1 {
            id: name.clone(),
            vendor: vendor_name(vendor.as_deref()),
            model: device.unwrap_or_else(|| "Unknown GPU".into()),
            driver: Availability::from_option(
                crate::utils::read_trimmed(path.join("driver").join("module"))
                    .or_else(|| {
                        std::fs::read_link(path.join("driver")).ok().map(|p| {
                            p.file_name()
                                .map(|s| s.to_string_lossy().into_owned())
                                .unwrap_or_default()
                        })
                    })
                    .filter(|s| !s.is_empty()),
                "Driver unknown",
            ),
            vram_total_bytes: Availability::none("VRAM not exposed without vendor tools"),
            vram_used_bytes: Availability::none("VRAM not exposed without vendor tools"),
            utilization_percent: Availability::none("Utilization not exposed without vendor tools"),
            memory_utilization_percent: Availability::none("Not available"),
            temperature_c: Availability::none("Not available"),
            clock_mhz: Availability::none("Not available"),
            power_watts: Availability::none("Not available"),
            source: "sysfs".into(),
        });
    }
    devices
}

fn vendor_name(id: Option<&str>) -> String {
    match id.map(|s| s.to_lowercase()) {
        Some(s) if s.contains("10de") => "NVIDIA".into(),
        Some(s) if s.contains("1002") => "AMD".into(),
        Some(s) if s.contains("8086") => "Intel".into(),
        Some(s) => s,
        None => "Unknown".into(),
    }
}

fn lspci_devices() -> Vec<GpuDeviceV1> {
    let Some(text) = run_command("lspci", &["-mm"], Duration::from_secs(2)) else {
        return Vec::new();
    };
    let mut devices = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let lower = line.to_lowercase();
        if !(lower.contains("vga") || lower.contains("3d controller") || lower.contains("display"))
        {
            continue;
        }
        devices.push(GpuDeviceV1 {
            id: format!("lspci-{i}"),
            vendor: if lower.contains("nvidia") {
                "NVIDIA".into()
            } else if lower.contains("amd") || lower.contains("advanced micro") {
                "AMD".into()
            } else if lower.contains("intel") {
                "Intel".into()
            } else {
                "Unknown".into()
            },
            model: first_line(line),
            driver: Availability::none("Driver not reported by lspci -mm"),
            vram_total_bytes: Availability::none("Not available"),
            vram_used_bytes: Availability::none("Not available"),
            utilization_percent: Availability::none("Not available"),
            memory_utilization_percent: Availability::none("Not available"),
            temperature_c: Availability::none("Not available"),
            clock_mhz: Availability::none("Not available"),
            power_watts: Availability::none("Not available"),
            source: "lspci".into(),
        });
    }
    devices
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gpu_collect_never_panics() {
        let snapshot = BestEffortGpuProvider.collect();
        assert_eq!(snapshot.schema_version, SCHEMA_VERSION);
        assert!(!snapshot.capability.id.is_empty());
    }
}
