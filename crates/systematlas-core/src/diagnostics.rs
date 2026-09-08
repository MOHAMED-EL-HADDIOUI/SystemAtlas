use crate::models::*;

pub fn analyze(snapshot: &SystemSnapshotV1) -> DiagnosticReportV1 {
    let mut results = Vec::new();
    cpu_rules(&snapshot.cpu, &mut results);
    memory_rules(&snapshot.memory, &mut results);
    disk_rules(&snapshot.disks, &mut results);
    network_rules(&snapshot.network, &mut results);
    service_rules(&snapshot.services, &mut results);
    port_rules(&snapshot.ports, &mut results);
    gpu_rules(&snapshot.gpu, &mut results);
    sensor_rules(&snapshot.sensors, &mut results);
    battery_rules(&snapshot.battery, &mut results);
    DiagnosticReportV1 {
        schema_version: SCHEMA_VERSION,
        collected_at: snapshot.collected_at,
        results,
    }
}

pub fn health_score(snapshot: &SystemSnapshotV1, report: &DiagnosticReportV1) -> HealthScoreV1 {
    let cpu = category(
        "cpu",
        "CPU",
        deduct_from_percent(snapshot.cpu.global_usage_percent),
        vec![format!(
            "CPU usage is {:.0}%",
            snapshot.cpu.global_usage_percent
        )],
    );
    let memory = category(
        "memory",
        "Memory",
        deduct_from_percent(snapshot.memory.usage_percent),
        vec![format!(
            "Memory usage is {:.0}% ({})",
            snapshot.memory.usage_percent,
            crate::utils::format_bytes(snapshot.memory.used_bytes)
        )],
    );
    let storage_pct = snapshot
        .disks
        .volumes
        .iter()
        .map(|v| v.usage_percent)
        .fold(0.0_f32, f32::max);
    let storage = category(
        "storage",
        "Storage",
        deduct_from_percent(storage_pct),
        vec![format!("Highest volume usage is {:.0}%", storage_pct)],
    );
    let temp = snapshot
        .sensors
        .readings
        .iter()
        .filter(|r| r.kind == "temperature")
        .map(|r| r.value)
        .fold(0.0_f32, f32::max);
    let temp_score = if snapshot.sensors.readings.is_empty() {
        100
    } else if temp >= 95.0 {
        40
    } else if temp >= 85.0 {
        65
    } else if temp >= 75.0 {
        80
    } else {
        100
    };
    let temperature = category(
        "temperature",
        "Temperature",
        temp_score,
        vec![if snapshot.sensors.readings.is_empty() {
            "No thermal sensors reported".into()
        } else {
            format!("Hottest sensor is {temp:.0}°C")
        }],
    );
    let network_score = if snapshot.network.default_route.available {
        100
    } else {
        55
    };
    let network = category(
        "network",
        "Network",
        network_score,
        vec![snapshot
            .network
            .default_route
            .value
            .clone()
            .unwrap_or_else(|| "No default route detected".into())],
    );
    let failed = snapshot.services.failed_count;
    let services = category(
        "services",
        "Services",
        if failed == 0 {
            100
        } else {
            (100 - failed * 8).max(40) as u8
        },
        vec![format!("{failed} failed service(s)")],
    );
    let battery = if snapshot.battery.batteries.is_empty() {
        category(
            "battery",
            "Battery",
            100,
            vec!["No battery detected".into()],
        )
    } else {
        let pct = snapshot.battery.batteries[0].percent;
        category(
            "battery",
            "Battery",
            deduct_from_percent(100.0 - pct),
            vec![format!("Charge {pct:.0}%")],
        )
    };

    let mut categories = vec![
        cpu,
        memory,
        storage,
        temperature,
        network,
        services,
        battery,
    ];
    for cat in &mut categories {
        let related: Vec<_> = report
            .results
            .iter()
            .filter(|r| r.category.eq_ignore_ascii_case(&cat.id))
            .map(|r| r.title.clone())
            .collect();
        cat.reasons.extend(related);
    }

    let overall =
        (categories.iter().map(|c| c.score as u32).sum::<u32>() / categories.len() as u32) as u8;
    let criticals = report
        .results
        .iter()
        .filter(|r| r.severity == Severity::Critical || r.severity == Severity::High)
        .count();
    let summary = if criticals == 0 {
        format!("Overall health {overall}/100. No high-severity issues.")
    } else {
        format!("Overall health {overall}/100. {criticals} high-severity finding(s).")
    };

    HealthScoreV1 {
        schema_version: SCHEMA_VERSION,
        collected_at: snapshot.collected_at,
        overall,
        categories,
        summary,
    }
}

fn category(id: &str, name: &str, score: u8, evidence: Vec<String>) -> HealthCategoryV1 {
    HealthCategoryV1 {
        id: id.into(),
        name: name.into(),
        score,
        reasons: vec![format!("Score derived from live telemetry ({score}/100)")],
        evidence,
    }
}

fn deduct_from_percent(used: f32) -> u8 {
    if used >= 95.0 {
        35
    } else if used >= 85.0 {
        55
    } else if used >= 70.0 {
        75
    } else {
        100
    }
}

fn cpu_rules(cpu: &CpuSnapshotV1, out: &mut Vec<DiagnosticResultV1>) {
    if cpu.global_usage_percent >= 90.0 {
        out.push(finding(
            "cpu-high",
            "cpu",
            Severity::High,
            "High CPU usage",
            "The processor is running near capacity, which can cause UI stutter and slow builds.",
            format!("Global CPU usage is {:.0}%.", cpu.global_usage_percent),
            "Inspect the process list and pause heavy compiles, VMs, or runaway tasks.",
            Confidence::High,
        ));
    }
    if let Some(temp) = cpu.temperature_c.value {
        if temp >= 90.0 {
            out.push(finding(
                "cpu-temp",
                "temperature",
                Severity::Critical,
                "CPU temperature is critical",
                "Sustained high CPU temperature can trigger throttling or shutdown.",
                format!("CPU temperature is {temp:.0}°C."),
                "Improve airflow, check fans, and reduce load.",
                Confidence::Medium,
            ));
        }
    }
}

fn memory_rules(memory: &MemorySnapshotV1, out: &mut Vec<DiagnosticResultV1>) {
    if memory.usage_percent >= 90.0 {
        out.push(finding(
            "mem-pressure",
            "memory",
            Severity::High,
            "High memory pressure",
            "RAM is nearly exhausted. The system may swap aggressively or kill processes.",
            format!("Memory usage is {:.0}%.", memory.usage_percent),
            "Close unused applications or stop unnecessary containers.",
            Confidence::High,
        ));
    }
    if memory.swap_total_bytes > 0 && memory.swap_percent >= 80.0 {
        out.push(finding(
            "swap-high",
            "memory",
            Severity::Medium,
            "Very high swap activity",
            "Heavy swap use usually means RAM is insufficient for the current workload.",
            format!("Swap usage is {:.0}%.", memory.swap_percent),
            "Reduce memory consumers or add RAM.",
            Confidence::High,
        ));
    }
}

fn disk_rules(disks: &DiskSnapshotV1, out: &mut Vec<DiagnosticResultV1>) {
    for vol in &disks.volumes {
        if vol.usage_percent >= 90.0 {
            out.push(finding(
                format!("disk-full-{}", vol.id),
                "storage",
                Severity::High,
                "Low disk space",
                "A volume is almost full. Logs, builds, and databases can fail.",
                format!("{} is {:.0}% full.", vol.mount_point, vol.usage_percent),
                "Delete unused files or move data off this volume.",
                Confidence::High,
            ));
        }
    }
}

fn network_rules(net: &NetworkSnapshotV1, out: &mut Vec<DiagnosticResultV1>) {
    if !net.default_route.available {
        out.push(finding(
            "net-no-route",
            "network",
            Severity::Medium,
            "No default route",
            "This machine may not have a working default gateway.",
            net.default_route
                .reason
                .clone()
                .unwrap_or_else(|| "Default route not detected".into()),
            "Check cable, Wi-Fi, or VPN configuration.",
            Confidence::Medium,
        ));
    }
    if !net.dns_servers.available {
        out.push(finding(
            "net-dns",
            "network",
            Severity::Low,
            "DNS configuration not detected",
            "SystemAtlas could not read local DNS resolvers.",
            net.dns_servers
                .reason
                .clone()
                .unwrap_or_else(|| "resolv.conf unavailable".into()),
            "Verify /etc/resolv.conf or your network manager DNS settings.",
            Confidence::Low,
        ));
    }
    for iface in &net.interfaces {
        if iface.receive_errors + iface.transmit_errors > 100 {
            out.push(finding(
                format!("net-errors-{}", iface.name),
                "network",
                Severity::Medium,
                "Network interface errors",
                "Error counters suggest a flaky link or driver issue.",
                format!(
                    "{} has {} rx errors and {} tx errors.",
                    iface.name, iface.receive_errors, iface.transmit_errors
                ),
                "Check cabling, Wi-Fi signal, or driver logs.",
                Confidence::Medium,
            ));
        }
    }
}

fn service_rules(services: &ServiceSnapshotV1, out: &mut Vec<DiagnosticResultV1>) {
    for svc in services.services.iter().filter(|s| s.failed).take(12) {
        out.push(finding(
            format!("svc-failed-{}", svc.id),
            "services",
            Severity::High,
            "Failed service",
            "A background service is in a failed state.",
            format!("{} is {}.", svc.display_name, svc.status),
            "Inspect the service logs. SystemAtlas does not change services unless you ask.",
            Confidence::High,
        ));
    }
}

fn port_rules(ports: &PortSnapshotV1, out: &mut Vec<DiagnosticResultV1>) {
    for sock in ports
        .sockets
        .iter()
        .filter(|s| s.listening && s.scope == AddressScope::Unspecified)
        .take(8)
    {
        if sock.local_port < 1024 {
            continue;
        }
        out.push(finding(
            format!("port-exposed-{}-{}", sock.protocol as u8, sock.local_port),
            "network",
            Severity::Low,
            "Potentially exposed service",
            "A process is listening on all interfaces.",
            format!(
                "{} is listening on {}:{}",
                sock.process
                    .value
                    .clone()
                    .unwrap_or_else(|| "unknown process".into()),
                sock.local_address,
                sock.local_port
            ),
            "Confirm this service is intended to be reachable beyond localhost.",
            Confidence::Medium,
        ));
    }
}

fn gpu_rules(gpu: &GpuSnapshotV1, out: &mut Vec<DiagnosticResultV1>) {
    for device in &gpu.devices {
        if let (Some(used), Some(total)) =
            (device.vram_used_bytes.value, device.vram_total_bytes.value)
        {
            let pct = percent(used, total);
            if pct >= 90.0 {
                out.push(finding(
                    format!("gpu-mem-{}", device.id),
                    "gpu",
                    Severity::Medium,
                    "GPU memory pressure",
                    "Video memory is nearly full.",
                    format!("{} VRAM is {:.0}% used.", device.model, pct),
                    "Close GPU-heavy apps or reduce workload batch size.",
                    Confidence::High,
                ));
            }
        }
    }
}

fn sensor_rules(sensors: &SensorSnapshotV1, out: &mut Vec<DiagnosticResultV1>) {
    for reading in &sensors.readings {
        if reading.kind == "temperature" && reading.value >= 95.0 {
            out.push(finding(
                format!("temp-{}", reading.id),
                "temperature",
                Severity::Critical,
                "High temperature",
                "A thermal sensor is reporting a dangerous temperature.",
                format!("{} is {:.0}{}.", reading.label, reading.value, reading.unit),
                "Reduce load and check cooling.",
                Confidence::Medium,
            ));
        }
    }
}

fn battery_rules(battery: &BatterySnapshotV1, out: &mut Vec<DiagnosticResultV1>) {
    for bat in &battery.batteries {
        if let Some(health) = bat.health_percent.value {
            if health <= 60.0 {
                out.push(finding(
                    "battery-health",
                    "battery",
                    Severity::Medium,
                    "Battery degradation",
                    "Reported battery health is significantly below design capacity.",
                    format!("Battery health is {health:.0}%."),
                    "Plan a battery replacement if runtime is insufficient.",
                    Confidence::Medium,
                ));
            }
        }
        if bat.percent <= 10.0 && bat.state.contains("discharg") {
            out.push(finding(
                "battery-low",
                "battery",
                Severity::High,
                "Battery almost empty",
                "The machine is running on a nearly empty battery.",
                format!("Charge is {:.0}%.", bat.percent),
                "Plug in AC power.",
                Confidence::High,
            ));
        }
    }
}

fn finding(
    id: impl Into<String>,
    category: &str,
    severity: Severity,
    title: &str,
    description: &str,
    evidence: impl Into<String>,
    recommendation: &str,
    confidence: Confidence,
) -> DiagnosticResultV1 {
    DiagnosticResultV1 {
        id: id.into(),
        category: category.into(),
        severity,
        title: title.into(),
        description: description.into(),
        evidence: evidence.into(),
        recommendation: recommendation.into(),
        confidence,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::linux_workstation_fixture;

    #[test]
    fn high_memory_is_diagnosed() {
        let mut snap = linux_workstation_fixture();
        snap.memory.usage_percent = 94.0;
        snap.memory.status = MetricStatus::High;
        let report = analyze(&snap);
        assert!(report.results.iter().any(|r| r.id == "mem-pressure"));
        let health = health_score(&snap, &report);
        assert!(health.overall < 100);
        assert!(health.categories.iter().any(|c| c.id == "memory"));
    }
}
