//! Deterministic snapshots for tests and browser preview. These are fictional
//! machines — never the host running the tests.

use crate::models::*;

pub fn linux_workstation_fixture() -> SystemSnapshotV1 {
    let collected_at = 1_700_000_000_000;
    SystemSnapshotV1 {
        schema_version: SCHEMA_VERSION,
        collected_at,
        system: SystemInfoV1 {
            schema_version: SCHEMA_VERSION,
            hostname: "atlas-dev".into(),
            os_name: "Linux".into(),
            os_version: "Fedora Linux 42".into(),
            distribution: Availability::some("Fedora Linux 42".into()),
            kernel: "Linux 6.14.4-200.fc42.x86_64".into(),
            kernel_version: "6.14.4".into(),
            architecture: "x86_64".into(),
            desktop_environment: Availability::some("GNOME".into()),
            uptime_seconds: 86_400 + 3_600,
            boot_time_unix: 1_699_913_600,
            motherboard: MotherboardInfoV1 {
                name: Availability::some("B650 Tomahawk".into()),
                vendor: Availability::some("MSI".into()),
                version: Availability::some("1.0".into()),
                serial: Availability::some("MB-SERIAL-001".into()),
            },
            bios: BiosInfoV1 {
                vendor: Availability::some("American Megatrends".into()),
                version: Availability::some("1.2.3".into()),
                date: Availability::some("03/12/2025".into()),
            },
            product: ProductInfoV1 {
                name: Availability::some("Desktop".into()),
                vendor: Availability::some("Custom".into()),
                version: Availability::some("1".into()),
                serial: Availability::some("SYS-SERIAL-001".into()),
            },
        },
        cpu: CpuSnapshotV1 {
            schema_version: SCHEMA_VERSION,
            collected_at,
            vendor: "AuthenticAMD".into(),
            brand: "AMD Ryzen 7 7700X".into(),
            architecture: "x86_64".into(),
            physical_cores: Availability::some(8),
            logical_cores: 16,
            global_usage_percent: 28.4,
            frequency_mhz: 4500,
            cores: (0..16)
                .map(|i| CpuCoreV1 {
                    name: format!("cpu{i}"),
                    usage_percent: 20.0 + (i as f32 * 1.2),
                    frequency_mhz: 4400 + i as u64 * 10,
                })
                .collect(),
            load_average: Availability::some(LoadAverageV1 {
                one: 1.12,
                five: 0.88,
                fifteen: 0.64,
            }),
            temperature_c: Availability::some(62.0),
            status: MetricStatus::Ok,
        },
        memory: MemorySnapshotV1 {
            schema_version: SCHEMA_VERSION,
            collected_at,
            total_bytes: 32 * 1024 * 1024 * 1024,
            used_bytes: 12 * 1024 * 1024 * 1024,
            available_bytes: 20 * 1024 * 1024 * 1024,
            free_bytes: 8 * 1024 * 1024 * 1024,
            cached_bytes: Availability::some(6 * 1024 * 1024 * 1024),
            swap_total_bytes: 8 * 1024 * 1024 * 1024,
            swap_used_bytes: 256 * 1024 * 1024,
            swap_free_bytes: 8 * 1024 * 1024 * 1024 - 256 * 1024 * 1024,
            usage_percent: 37.5,
            swap_percent: 3.1,
            status: MetricStatus::Ok,
            top_consumers: vec![
                consumer(4421, "chrome", 3_200_000_000),
                consumer(881, "dockerd", 2_400_000_000),
                consumer(2204, "code", 1_700_000_000),
            ],
        },
        gpu: GpuSnapshotV1 {
            schema_version: SCHEMA_VERSION,
            collected_at,
            devices: vec![GpuDeviceV1 {
                id: "nvidia-0".into(),
                vendor: "NVIDIA".into(),
                model: "GeForce RTX 4070".into(),
                driver: Availability::some("560.35".into()),
                vram_total_bytes: Availability::some(12 * 1024 * 1024 * 1024),
                vram_used_bytes: Availability::some(3 * 1024 * 1024 * 1024),
                utilization_percent: Availability::some(18.0),
                memory_utilization_percent: Availability::some(25.0),
                temperature_c: Availability::some(54.0),
                clock_mhz: Availability::some(2100),
                power_watts: Availability::some(42.0),
                source: "nvidia-smi".into(),
            }],
            capability: CapabilityStatus::supported("gpu", "GPU"),
        },
        disks: DiskSnapshotV1 {
            schema_version: SCHEMA_VERSION,
            collected_at,
            volumes: vec![DiskVolumeV1 {
                id: "nvme0n1p2:/".into(),
                device: "/dev/nvme0n1p2".into(),
                model: Availability::some("Samsung SSD 990 PRO 2TB".into()),
                mount_point: "/".into(),
                file_system: "btrfs".into(),
                kind: "ssd".into(),
                total_bytes: 2_000_000_000_000,
                used_bytes: 640_000_000_000,
                free_bytes: 1_360_000_000_000,
                usage_percent: 32.0,
                is_removable: false,
                is_read_only: false,
                read_bytes: Availability::some(12_000_000_000),
                write_bytes: Availability::some(8_000_000_000),
                read_ops: Availability::none("I/O ops not reported"),
                write_ops: Availability::none("I/O ops not reported"),
                read_bytes_per_sec: Availability::some(2_400_000.0),
                write_bytes_per_sec: Availability::some(800_000.0),
                smart: Availability::none("SMART not collected by default"),
                status: MetricStatus::Ok,
            }],
        },
        network: NetworkSnapshotV1 {
            schema_version: SCHEMA_VERSION,
            collected_at,
            interfaces: vec![
                NetworkInterfaceV1 {
                    name: "lo".into(),
                    kind: "loopback".into(),
                    state: "Up".into(),
                    ipv4: vec!["127.0.0.1".into()],
                    ipv6: vec!["::1".into()],
                    mac: Availability::none("No MAC address"),
                    mtu: Availability::some(65536),
                    link_speed_mbps: Availability::none("n/a"),
                    received_bytes: 1_024,
                    transmitted_bytes: 1_024,
                    received_packets: 12,
                    transmitted_packets: 12,
                    receive_errors: 0,
                    transmit_errors: 0,
                    receive_drops: Availability::some(0),
                    transmit_drops: Availability::some(0),
                    rx_bytes_per_sec: 0.0,
                    tx_bytes_per_sec: 0.0,
                },
                NetworkInterfaceV1 {
                    name: "enp8s0".into(),
                    kind: "ethernet".into(),
                    state: "Up".into(),
                    ipv4: vec!["192.168.1.42".into()],
                    ipv6: vec!["fe80::1".into()],
                    mac: Availability::some("aa:bb:cc:dd:ee:ff".into()),
                    mtu: Availability::some(1500),
                    link_speed_mbps: Availability::some(1000),
                    received_bytes: 90_000_000_000,
                    transmitted_bytes: 12_000_000_000,
                    received_packets: 80_000_000,
                    transmitted_packets: 20_000_000,
                    receive_errors: 0,
                    transmit_errors: 0,
                    receive_drops: Availability::some(0),
                    transmit_drops: Availability::some(0),
                    rx_bytes_per_sec: 125_000.0,
                    tx_bytes_per_sec: 18_000.0,
                },
            ],
            aggregate_rx_bytes_per_sec: 125_000.0,
            aggregate_tx_bytes_per_sec: 18_000.0,
            default_route: Availability::some("enp8s0".into()),
            dns_servers: Availability::some(vec!["1.1.1.1".into(), "8.8.8.8".into()]),
        },
        processes: ProcessSnapshotV1 {
            schema_version: SCHEMA_VERSION,
            collected_at,
            processes: vec![
                process(4421, 1, "chrome", 12.2, 3_200_000_000, "alice"),
                process(881, 1, "dockerd", 4.1, 2_400_000_000, "root"),
                process(2204, 1, "code", 6.8, 1_700_000_000, "alice"),
                process(99, 1, "systemd", 0.1, 12_000_000, "root"),
            ],
            count: 4,
        },
        services: ServiceSnapshotV1 {
            schema_version: SCHEMA_VERSION,
            collected_at,
            services: vec![
                service("sshd.service", "sshd", "active/running", false),
                service(
                    "NetworkManager.service",
                    "NetworkManager",
                    "active/running",
                    false,
                ),
                service("failed-demo.service", "failed-demo", "failed/failed", true),
            ],
            failed_count: 1,
            capability: CapabilityStatus::supported("services", "Services"),
        },
        ports: PortSnapshotV1 {
            schema_version: SCHEMA_VERSION,
            collected_at,
            sockets: vec![
                socket(
                    SocketProtocol::Tcp,
                    "127.0.0.1",
                    3000,
                    "0.0.0.0",
                    0,
                    "LISTEN",
                    2204,
                    "code",
                    AddressScope::Localhost,
                    true,
                ),
                socket(
                    SocketProtocol::Tcp,
                    "0.0.0.0",
                    22,
                    "0.0.0.0",
                    0,
                    "LISTEN",
                    512,
                    "sshd",
                    AddressScope::Unspecified,
                    true,
                ),
                socket(
                    SocketProtocol::Tcp,
                    "192.168.1.42",
                    44321,
                    "93.184.216.34",
                    443,
                    "ESTABLISHED",
                    4421,
                    "chrome",
                    AddressScope::Lan,
                    false,
                ),
            ],
            listening_count: 2,
            established_count: 1,
            capability: CapabilityStatus::supported("ports", "Ports"),
        },
        sensors: SensorSnapshotV1 {
            schema_version: SCHEMA_VERSION,
            collected_at,
            readings: vec![SensorReadingV1 {
                id: "k10temp".into(),
                label: "CPU Tctl".into(),
                kind: "temperature".into(),
                value: 62.0,
                unit: "°C".into(),
                max: Availability::some(90.0),
                critical: Availability::some(100.0),
            }],
            capability: CapabilityStatus::supported("sensors", "Sensors"),
        },
        battery: BatterySnapshotV1 {
            schema_version: SCHEMA_VERSION,
            collected_at,
            batteries: vec![],
            capability: CapabilityStatus::unsupported("battery", "Battery", "No battery detected"),
        },
        software: SoftwareSnapshotV1 {
            schema_version: SCHEMA_VERSION,
            collected_at,
            tools: vec![
                tool(
                    "node",
                    "Node.js",
                    SoftwareCategory::Language,
                    "24.19.0",
                    "/usr/bin/node",
                ),
                tool(
                    "python",
                    "Python",
                    SoftwareCategory::Language,
                    "3.13.2",
                    "/usr/bin/python3",
                ),
                tool(
                    "rustc",
                    "Rust",
                    SoftwareCategory::Language,
                    "1.88.0",
                    "/home/alice/.cargo/bin/rustc",
                ),
                tool(
                    "go",
                    "Go",
                    SoftwareCategory::Language,
                    "1.24.1",
                    "/usr/bin/go",
                ),
                tool(
                    "git",
                    "Git",
                    SoftwareCategory::Vcs,
                    "2.49.0",
                    "/usr/bin/git",
                ),
                tool(
                    "docker",
                    "Docker",
                    SoftwareCategory::Container,
                    "29.0.0",
                    "/usr/bin/docker",
                ),
                tool(
                    "cargo",
                    "Cargo",
                    SoftwareCategory::PackageManager,
                    "1.88.0",
                    "/home/alice/.cargo/bin/cargo",
                ),
                tool(
                    "pnpm",
                    "pnpm",
                    SoftwareCategory::PackageManager,
                    "10.6.0",
                    "/usr/bin/pnpm",
                ),
            ],
        },
    }
}

pub fn windows_laptop_fixture() -> SystemSnapshotV1 {
    let mut snap = linux_workstation_fixture();
    snap.system.hostname = "ATLAS-WIN".into();
    snap.system.os_name = "Windows".into();
    snap.system.os_version = "Windows 11 Pro 24H2".into();
    snap.system.distribution = Availability::some("Windows 11".into());
    snap.system.kernel = "10.0.26100".into();
    snap.system.desktop_environment = Availability::some("Windows Shell".into());
    snap.battery = BatterySnapshotV1 {
        schema_version: SCHEMA_VERSION,
        collected_at: snap.collected_at,
        batteries: vec![BatteryInfoV1 {
            vendor: Availability::some("SMP".into()),
            model: Availability::some("Laptop Battery".into()),
            percent: 72.0,
            state: "discharging".into(),
            health_percent: Availability::some(88.0),
            cycle_count: Availability::some(214),
            voltage_v: Availability::some(12.4),
            energy_rate_w: Availability::some(9.1),
            time_to_empty_seconds: Availability::some(14_400),
            time_to_full_seconds: Availability::none("Not charging"),
            power_source: "battery".into(),
        }],
        capability: CapabilityStatus::supported("battery", "Battery"),
    };
    snap
}

pub fn macos_studio_fixture() -> SystemSnapshotV1 {
    let mut snap = linux_workstation_fixture();
    snap.system.hostname = "atlas-mac".into();
    snap.system.os_name = "macOS".into();
    snap.system.os_version = "macOS 15.4".into();
    snap.system.distribution = Availability::some("macOS".into());
    snap.system.kernel = "Darwin 24.4.0".into();
    snap.system.architecture = "aarch64".into();
    snap.system.desktop_environment = Availability::some("Aqua".into());
    snap.cpu.brand = "Apple M4".into();
    snap.cpu.vendor = "Apple".into();
    snap.gpu.devices = vec![GpuDeviceV1 {
        id: "apple-gpu".into(),
        vendor: "Apple".into(),
        model: "M4 GPU".into(),
        driver: Availability::some("macOS".into()),
        vram_total_bytes: Availability::none("Unified memory"),
        vram_used_bytes: Availability::none("Unified memory"),
        utilization_percent: Availability::some(11.0),
        memory_utilization_percent: Availability::none("Not reported"),
        temperature_c: Availability::none("Not reported"),
        clock_mhz: Availability::none("Not reported"),
        power_watts: Availability::none("Not reported"),
        source: "fixture".into(),
    }];
    snap
}

pub fn sample_events() -> Vec<SystemEventV1> {
    vec![
        SystemEventV1 {
            id: "evt-1".into(),
            collected_at: 1_700_000_000_000,
            kind: SystemEventKind::ServiceFailed,
            title: "Service failed".into(),
            detail: "failed-demo.service is failed/failed.".into(),
            severity: Severity::High,
            category: "services".into(),
        },
        SystemEventV1 {
            id: "evt-2".into(),
            collected_at: 1_699_999_000_000,
            kind: SystemEventKind::PortAppeared,
            title: "Listening port appeared".into(),
            detail: "code is listening on 127.0.0.1:3000".into(),
            severity: Severity::Info,
            category: "network".into(),
        },
    ]
}

pub fn sample_history(now: i64) -> Vec<HistoryPointV1> {
    (0..60)
        .map(|i| {
            let t = now - (60 - i) * 60_000;
            HistoryPointV1 {
                ts: t,
                cpu_percent: 20.0 + ((i % 17) as f32),
                memory_percent: 35.0 + ((i % 9) as f32) * 0.4,
                swap_percent: 3.0,
                gpu_percent: Some(10.0 + ((i % 5) as f32)),
                disk_percent: Some(32.0),
                net_rx_bps: 80_000.0 + (i as f64) * 400.0,
                net_tx_bps: 12_000.0 + (i as f64) * 80.0,
            }
        })
        .collect()
}

fn consumer(pid: u32, name: &str, memory_bytes: u64) -> MemoryConsumerV1 {
    MemoryConsumerV1 {
        pid,
        name: name.into(),
        memory_bytes,
    }
}

fn process(pid: u32, parent: u32, name: &str, cpu: f32, mem: u64, user: &str) -> ProcessInfoV1 {
    ProcessInfoV1 {
        pid,
        parent_pid: Availability::some(parent),
        name: name.into(),
        exe_path: Availability::some(format!("/usr/bin/{name}")),
        user: Availability::some(user.into()),
        cpu_percent: cpu,
        memory_bytes: mem,
        virtual_memory_bytes: mem * 2,
        disk_read_bytes: 1_000_000,
        disk_write_bytes: 200_000,
        status: "Run".into(),
        start_time_unix: 1_699_920_000,
        command: Availability::some(name.into()),
    }
}

fn service(id: &str, name: &str, status: &str, failed: bool) -> ServiceInfoV1 {
    ServiceInfoV1 {
        id: id.into(),
        name: name.into(),
        display_name: name.into(),
        status: status.into(),
        startup: Availability::some("enabled".into()),
        pid: Availability::none("Not in fixture"),
        executable: Availability::none("Not in fixture"),
        description: Availability::some(format!("{name} service")),
        failed,
    }
}

fn socket(
    protocol: SocketProtocol,
    local_address: &str,
    local_port: u16,
    remote_address: &str,
    remote_port: u16,
    state: &str,
    pid: u32,
    process: &str,
    scope: AddressScope,
    listening: bool,
) -> SocketInfoV1 {
    SocketInfoV1 {
        protocol,
        local_address: local_address.into(),
        local_port,
        remote_address: remote_address.into(),
        remote_port,
        state: state.into(),
        pid: Availability::some(pid),
        process: Availability::some(process.into()),
        executable: Availability::some(format!("/usr/bin/{process}")),
        scope,
        listening,
    }
}

fn tool(
    id: &str,
    name: &str,
    category: SoftwareCategory,
    version: &str,
    path: &str,
) -> SoftwareInfoV1 {
    SoftwareInfoV1 {
        id: id.into(),
        name: name.into(),
        category,
        version: Availability::some(version.into()),
        path: Availability::some(path.into()),
        status: "installed".into(),
        source: "PATH".into(),
        notes: Availability::none("No extra notes"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linux_fixture_is_serializable() {
        let snap = linux_workstation_fixture();
        let json = serde_json::to_string(&snap).unwrap();
        assert!(json.contains("atlas-dev"));
        assert_eq!(snap.schema_version, SCHEMA_VERSION);
    }
}
