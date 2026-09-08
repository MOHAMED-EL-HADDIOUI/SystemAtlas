//! Independently testable system collectors. All OS-specific details stay here
//! and are normalized into the V1 DTOs.

mod battery;
mod gpu;
mod ports;
mod services;
mod software;

use std::collections::HashMap;
use std::time::Instant;

use sysinfo::{
    Components, DiskKind, Disks, Networks, ProcessRefreshKind, ProcessesToUpdate, RefreshKind,
    System, Users,
};

use crate::models::*;
use crate::platform;
use crate::providers::{
    PlatformBatteryProvider, PlatformGpuProvider, PlatformPortProvider, PlatformSensorProvider,
    PlatformServiceProvider, PlatformSoftwareProvider,
};
use crate::utils::{os_to_string, path_to_string};

pub use battery::StarshipBatteryProvider;
pub use gpu::BestEffortGpuProvider;
pub use ports::OsPortProvider;
pub use services::OsServiceProvider;
pub use software::PathSoftwareProvider;

struct NetSample {
    rx: u64,
    tx: u64,
    at: Instant,
}

struct DiskSample {
    read: u64,
    write: u64,
    at: Instant,
}

/// Shared collector engine. One instance is reused so CPU/network rates have a baseline.
pub struct Engine {
    sys: System,
    networks: Networks,
    disks: Disks,
    components: Components,
    users: Users,
    prev_net: HashMap<String, NetSample>,
    prev_disk: HashMap<String, DiskSample>,
    gpu: BestEffortGpuProvider,
    services: OsServiceProvider,
    ports: OsPortProvider,
    battery: StarshipBatteryProvider,
    software: PathSoftwareProvider,
}

impl Engine {
    pub fn new() -> Self {
        let mut sys = System::new_with_specifics(
            RefreshKind::nothing()
                .with_cpu(sysinfo::CpuRefreshKind::everything())
                .with_memory(sysinfo::MemoryRefreshKind::everything()),
        );
        sys.refresh_cpu_all();
        sys.refresh_memory();
        Self {
            sys,
            networks: Networks::new_with_refreshed_list(),
            disks: Disks::new_with_refreshed_list(),
            components: Components::new_with_refreshed_list(),
            users: Users::new_with_refreshed_list(),
            prev_net: HashMap::new(),
            prev_disk: HashMap::new(),
            gpu: BestEffortGpuProvider,
            services: OsServiceProvider,
            ports: OsPortProvider,
            battery: StarshipBatteryProvider,
            software: PathSoftwareProvider,
        }
    }

    pub fn refresh_fast(&mut self) {
        self.sys.refresh_cpu_all();
        self.sys.refresh_memory();
        self.networks.refresh(true);
    }

    pub fn refresh_normal(&mut self) {
        self.refresh_fast();
        self.sys.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::everything().without_tasks(),
        );
        self.disks.refresh(true);
        self.components.refresh(true);
        self.users.refresh();
    }

    pub fn collect_system(&self) -> SystemInfoV1 {
        collect_system()
    }

    pub fn collect_cpu(&self) -> CpuSnapshotV1 {
        collect_cpu(&self.sys, &self.components)
    }

    pub fn collect_memory(&self) -> MemorySnapshotV1 {
        collect_memory(&self.sys)
    }

    pub fn collect_network(&mut self) -> NetworkSnapshotV1 {
        collect_network(&self.networks, &mut self.prev_net)
    }

    pub fn collect_disks(&mut self) -> DiskSnapshotV1 {
        collect_disks(&self.disks, &mut self.prev_disk)
    }

    pub fn collect_processes(&self) -> ProcessSnapshotV1 {
        collect_processes(&self.sys, &self.users)
    }

    pub fn collect_sensors(&self) -> SensorSnapshotV1 {
        collect_sensors(&self.components)
    }

    pub fn collect_gpu(&self) -> GpuSnapshotV1 {
        self.gpu.collect()
    }

    pub fn collect_services(&self) -> ServiceSnapshotV1 {
        self.services.collect()
    }

    pub fn collect_ports(&self) -> PortSnapshotV1 {
        let mut snapshot = self.ports.collect();
        resolve_port_processes(&mut snapshot, &self.sys);
        snapshot
    }

    pub fn collect_battery(&self) -> BatterySnapshotV1 {
        self.battery.collect()
    }

    pub fn collect_software(&self) -> SoftwareSnapshotV1 {
        self.software.collect()
    }

    pub fn collect_fast(&mut self) -> FastTelemetryV1 {
        self.refresh_fast();
        FastTelemetryV1 {
            schema_version: SCHEMA_VERSION,
            collected_at: now_millis(),
            cpu: self.collect_cpu(),
            memory: self.collect_memory(),
            network: self.collect_network(),
        }
    }

    pub fn collect_snapshot(&mut self) -> SystemSnapshotV1 {
        self.refresh_normal();
        SystemSnapshotV1 {
            schema_version: SCHEMA_VERSION,
            collected_at: now_millis(),
            system: self.collect_system(),
            cpu: self.collect_cpu(),
            memory: self.collect_memory(),
            gpu: self.collect_gpu(),
            disks: self.collect_disks(),
            network: self.collect_network(),
            processes: self.collect_processes(),
            services: self.collect_services(),
            ports: self.collect_ports(),
            sensors: self.collect_sensors(),
            battery: self.collect_battery(),
            software: self.collect_software(),
        }
    }

    pub fn process_by_pid(&self, pid: u32) -> Option<&sysinfo::Process> {
        self.sys.process(sysinfo::Pid::from_u32(pid))
    }

    pub fn refresh_one_process(&mut self, pid: u32) {
        let pid = sysinfo::Pid::from_u32(pid);
        self.sys
            .refresh_processes(ProcessesToUpdate::Some(&[pid]), true);
    }
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}

pub fn collect_system() -> SystemInfoV1 {
    let mut info = SystemInfoV1 {
        schema_version: SCHEMA_VERSION,
        hostname: System::host_name().unwrap_or_else(|| "unknown".into()),
        os_name: System::name().unwrap_or_else(|| std::env::consts::OS.into()),
        os_version: System::long_os_version()
            .or_else(System::os_version)
            .unwrap_or_else(|| "unknown".into()),
        distribution: Availability::from_option(
            platform::distribution_name(),
            "Distribution not detected",
        ),
        kernel: System::kernel_long_version(),
        kernel_version: System::kernel_version().unwrap_or_else(|| "unknown".into()),
        architecture: System::cpu_arch(),
        desktop_environment: Availability::from_option(
            platform::desktop_environment(),
            "Desktop environment not detected",
        ),
        uptime_seconds: System::uptime(),
        boot_time_unix: System::boot_time(),
        motherboard: MotherboardInfoV1 {
            name: Availability::none("Not collected yet"),
            vendor: Availability::none("Not collected yet"),
            version: Availability::none("Not collected yet"),
            serial: Availability::none("Not collected yet"),
        },
        bios: BiosInfoV1 {
            vendor: Availability::none("BIOS not available"),
            version: Availability::none("BIOS not available"),
            date: Availability::none("BIOS not available"),
        },
        product: ProductInfoV1 {
            name: Availability::none("Not collected yet"),
            vendor: Availability::none("Not collected yet"),
            version: Availability::none("Not collected yet"),
            serial: Availability::none("Not collected yet"),
        },
    };

    if let Some(mb) = sysinfo::Motherboard::new() {
        info.motherboard.name =
            Availability::from_option(mb.name(), "Motherboard name unavailable");
        info.motherboard.vendor =
            Availability::from_option(mb.vendor_name(), "Motherboard vendor unavailable");
        info.motherboard.version =
            Availability::from_option(mb.version(), "Motherboard version unavailable");
        info.motherboard.serial =
            Availability::from_option(mb.serial_number(), "Motherboard serial unavailable");
    }

    info.product.name =
        Availability::from_option(sysinfo::Product::name(), "Product name unavailable");
    info.product.vendor = Availability::from_option(
        sysinfo::Product::vendor_name(),
        "Product vendor unavailable",
    );
    info.product.version =
        Availability::from_option(sysinfo::Product::version(), "Product version unavailable");
    info.product.serial = Availability::from_option(
        sysinfo::Product::serial_number(),
        "Product serial unavailable",
    );

    #[cfg(target_os = "linux")]
    platform::linux::fill_dmi(&mut info);

    if !info.distribution.available {
        if let Some(name) = System::name() {
            info.distribution = Availability::some(name);
        }
    }
    info
}

fn collect_cpu(sys: &System, components: &Components) -> CpuSnapshotV1 {
    let cpus = sys.cpus();
    let (vendor, brand, frequency) = cpus
        .first()
        .map(|c| {
            (
                c.vendor_id().to_string(),
                c.brand().trim().to_string(),
                c.frequency(),
            )
        })
        .unwrap_or_else(|| ("unknown".into(), "unknown".into(), 0));

    let cores: Vec<CpuCoreV1> = cpus
        .iter()
        .map(|cpu| CpuCoreV1 {
            name: cpu.name().to_string(),
            usage_percent: cpu.cpu_usage(),
            frequency_mhz: cpu.frequency(),
        })
        .collect();

    let usage = sys.global_cpu_usage();
    let load = System::load_average();
    let temperature_c = cpu_temperature(components);

    CpuSnapshotV1 {
        schema_version: SCHEMA_VERSION,
        collected_at: now_millis(),
        vendor,
        brand,
        architecture: System::cpu_arch(),
        physical_cores: Availability::from_option(
            System::physical_core_count().map(|n| n as u32),
            "Physical core count unavailable",
        ),
        logical_cores: cpus.len() as u32,
        global_usage_percent: usage,
        frequency_mhz: frequency,
        cores,
        load_average: Availability::some(LoadAverageV1 {
            one: load.one,
            five: load.five,
            fifteen: load.fifteen,
        }),
        temperature_c,
        status: MetricStatus::from_percent(usage),
    }
}

fn cpu_temperature(components: &Components) -> Availability<f32> {
    let mut best: Option<f32> = None;
    for component in components.iter() {
        let label = component.label().to_lowercase();
        if let Some(temp) = component.temperature() {
            if label.contains("cpu") || label.contains("tdie") || label.contains("package") {
                return Availability::some(temp);
            }
            best = Some(best.map_or(temp, |b| b.max(temp)));
        }
    }
    Availability::from_option(best, "CPU temperature unavailable on this system")
}

fn collect_memory(sys: &System) -> MemorySnapshotV1 {
    let total = sys.total_memory();
    let used = sys.used_memory();
    let available = sys.available_memory();
    let free = sys.free_memory();
    let swap_total = sys.total_swap();
    let swap_used = sys.used_swap();
    let cached = {
        #[cfg(target_os = "linux")]
        {
            platform::linux::cached_memory_bytes()
        }
        #[cfg(not(target_os = "linux"))]
        {
            None
        }
    };

    let mut consumers: Vec<MemoryConsumerV1> = sys
        .processes()
        .values()
        .map(|p| MemoryConsumerV1 {
            pid: p.pid().as_u32(),
            name: os_to_string(p.name()),
            memory_bytes: p.memory(),
        })
        .collect();
    consumers.sort_by(|a, b| b.memory_bytes.cmp(&a.memory_bytes));
    consumers.truncate(8);

    MemorySnapshotV1 {
        schema_version: SCHEMA_VERSION,
        collected_at: now_millis(),
        total_bytes: total,
        used_bytes: used,
        available_bytes: available,
        free_bytes: free,
        cached_bytes: Availability::from_option(cached, "Cached memory not reported"),
        swap_total_bytes: swap_total,
        swap_used_bytes: swap_used,
        swap_free_bytes: swap_total.saturating_sub(swap_used),
        usage_percent: 0.0,
        swap_percent: 0.0,
        status: MetricStatus::Unknown,
        top_consumers: consumers,
    }
    .with_usage()
}

fn collect_network(
    networks: &Networks,
    prev: &mut HashMap<String, NetSample>,
) -> NetworkSnapshotV1 {
    let now = Instant::now();
    let mut interfaces = Vec::new();
    let mut agg_rx = 0.0;
    let mut agg_tx = 0.0;
    let addrs = interface_addresses();

    for (name, data) in networks.iter() {
        let rx = data.total_received();
        let tx = data.total_transmitted();
        let (rx_rate, tx_rate) = match prev.get(name) {
            Some(sample) => {
                let secs = now.duration_since(sample.at).as_secs_f64().max(0.001);
                (
                    rx.saturating_sub(sample.rx) as f64 / secs,
                    tx.saturating_sub(sample.tx) as f64 / secs,
                )
            }
            None => (0.0, 0.0),
        };
        prev.insert(name.clone(), NetSample { rx, tx, at: now });
        agg_rx += rx_rate;
        agg_tx += tx_rate;

        let (ipv4, ipv6) = addrs.get(name).cloned().unwrap_or_default();
        let mac = data.mac_address().to_string();
        let mac = if mac == "00:00:00:00:00:00" {
            Availability::none("No MAC address")
        } else {
            Availability::some(mac)
        };

        interfaces.push(NetworkInterfaceV1 {
            name: name.clone(),
            kind: classify_iface(name),
            state: format!("{:?}", data.operational_state()),
            ipv4,
            ipv6,
            mac,
            mtu: Availability::some(data.mtu()),
            link_speed_mbps: Availability::none("Link speed not reported by sysinfo"),
            received_bytes: rx,
            transmitted_bytes: tx,
            received_packets: data.total_packets_received(),
            transmitted_packets: data.total_packets_transmitted(),
            receive_errors: data.total_errors_on_received(),
            transmit_errors: data.total_errors_on_transmitted(),
            receive_drops: Availability::none("Drop counters not reported"),
            transmit_drops: Availability::none("Drop counters not reported"),
            rx_bytes_per_sec: rx_rate,
            tx_bytes_per_sec: tx_rate,
        });
    }

    NetworkSnapshotV1 {
        schema_version: SCHEMA_VERSION,
        collected_at: now_millis(),
        interfaces,
        aggregate_rx_bytes_per_sec: agg_rx,
        aggregate_tx_bytes_per_sec: agg_tx,
        default_route: Availability::from_option(
            platform::default_route(),
            "Default route unknown",
        ),
        dns_servers: Availability::from_option(platform::dns_servers(), "DNS servers unknown"),
    }
}

fn interface_addresses() -> HashMap<String, (Vec<String>, Vec<String>)> {
    let mut map: HashMap<String, (Vec<String>, Vec<String>)> = HashMap::new();
    if let Ok(addrs) = if_addrs::get_if_addrs() {
        for addr in addrs {
            let entry = map.entry(addr.name.clone()).or_default();
            let ip = addr.ip().to_string();
            if addr.ip().is_ipv4() {
                entry.0.push(ip);
            } else {
                entry.1.push(ip);
            }
        }
    }
    map
}

fn classify_iface(name: &str) -> String {
    let n = name.to_lowercase();
    if n.starts_with("lo") {
        "loopback".into()
    } else if n.starts_with("wl") || n.starts_with("wifi") || n.starts_with("en0") {
        "wifi".into()
    } else if n.starts_with("docker") || n.starts_with("veth") || n.starts_with("br-") {
        "virtual".into()
    } else if n.starts_with("tun") || n.starts_with("tap") || n.starts_with("wg") {
        "tunnel".into()
    } else {
        "ethernet".into()
    }
}

fn collect_disks(disks: &Disks, prev: &mut HashMap<String, DiskSample>) -> DiskSnapshotV1 {
    let now = Instant::now();
    let mut volumes = Vec::new();
    for disk in disks.iter() {
        let mount = path_to_string(disk.mount_point());
        let device = os_to_string(disk.name());
        let id = format!("{device}:{mount}");
        let total = disk.total_space();
        let available = disk.available_space();
        let used = total.saturating_sub(available);
        let usage = disk.usage();
        let read = usage.total_read_bytes;
        let write = usage.total_written_bytes;
        let (read_rate, write_rate) = match prev.get(&id) {
            Some(sample) => {
                let secs = now.duration_since(sample.at).as_secs_f64().max(0.001);
                (
                    read.saturating_sub(sample.read) as f64 / secs,
                    write.saturating_sub(sample.write) as f64 / secs,
                )
            }
            None => (0.0, 0.0),
        };
        prev.insert(
            id.clone(),
            DiskSample {
                read,
                write,
                at: now,
            },
        );
        let usage_percent = percent(used, total);
        volumes.push(DiskVolumeV1 {
            id,
            device,
            model: Availability::none("Disk model not reported"),
            mount_point: mount,
            file_system: os_to_string(disk.file_system()),
            kind: match disk.kind() {
                DiskKind::HDD => "hdd".into(),
                DiskKind::SSD => "ssd".into(),
                DiskKind::Unknown(_) => "unknown".into(),
            },
            total_bytes: total,
            used_bytes: used,
            free_bytes: available,
            usage_percent,
            is_removable: disk.is_removable(),
            is_read_only: disk.is_read_only(),
            read_bytes: Availability::some(read),
            write_bytes: Availability::some(write),
            read_ops: Availability::none("I/O ops not reported"),
            write_ops: Availability::none("I/O ops not reported"),
            read_bytes_per_sec: Availability::some(read_rate),
            write_bytes_per_sec: Availability::some(write_rate),
            smart: Availability::none(
                "SMART requires elevated permissions and is not collected by default",
            ),
            status: MetricStatus::from_percent(usage_percent),
        });
    }
    DiskSnapshotV1 {
        schema_version: SCHEMA_VERSION,
        collected_at: now_millis(),
        volumes,
    }
}

fn collect_processes(sys: &System, users: &Users) -> ProcessSnapshotV1 {
    let mut processes: Vec<ProcessInfoV1> = sys
        .processes()
        .values()
        .map(|p| {
            let user = p
                .user_id()
                .and_then(|id| users.get_user_by_id(id))
                .map(|u| u.name().to_string());
            let cmd = p.cmd();
            let command = if cmd.is_empty() {
                None
            } else {
                Some(cmd.iter().map(os_to_string).collect::<Vec<_>>().join(" "))
            };
            ProcessInfoV1 {
                pid: p.pid().as_u32(),
                parent_pid: Availability::from_option(
                    p.parent().map(|pid| pid.as_u32()),
                    "No parent",
                ),
                name: os_to_string(p.name()),
                exe_path: Availability::from_option(
                    p.exe().map(path_to_string),
                    "Executable path unavailable",
                ),
                user: Availability::from_option(user, "User unavailable"),
                cpu_percent: p.cpu_usage(),
                memory_bytes: p.memory(),
                virtual_memory_bytes: p.virtual_memory(),
                disk_read_bytes: p.disk_usage().total_read_bytes,
                disk_write_bytes: p.disk_usage().total_written_bytes,
                status: format!("{:?}", p.status()),
                start_time_unix: p.start_time(),
                command: Availability::from_option(command, "Command line unavailable"),
            }
        })
        .collect();
    processes.sort_by(|a, b| {
        b.cpu_percent
            .partial_cmp(&a.cpu_percent)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let count = processes.len();
    ProcessSnapshotV1 {
        schema_version: SCHEMA_VERSION,
        collected_at: now_millis(),
        processes,
        count,
    }
}

fn collect_sensors(components: &Components) -> SensorSnapshotV1 {
    let readings: Vec<SensorReadingV1> = components
        .iter()
        .filter_map(|c| {
            let value = c.temperature()?;
            Some(SensorReadingV1 {
                id: c.label().to_string(),
                label: c.label().to_string(),
                kind: "temperature".into(),
                value,
                unit: "°C".into(),
                max: Availability::from_option(c.max(), "Max not reported"),
                critical: Availability::from_option(c.critical(), "Critical not reported"),
            })
        })
        .collect();
    let capability = if readings.is_empty() {
        CapabilityStatus::unsupported("sensors", "Sensors", "No thermal sensors reported")
    } else {
        CapabilityStatus::supported("sensors", "Sensors")
    };
    SensorSnapshotV1 {
        schema_version: SCHEMA_VERSION,
        collected_at: now_millis(),
        readings,
        capability,
    }
}

impl PlatformSensorProvider for Engine {
    fn collect(&self) -> SensorSnapshotV1 {
        collect_sensors(&self.components)
    }
}

fn resolve_port_processes(snapshot: &mut PortSnapshotV1, sys: &System) {
    for socket in &mut snapshot.sockets {
        if let Some(pid) = socket.pid.value {
            if let Some(proc) = sys.process(sysinfo::Pid::from_u32(pid)) {
                socket.process = Availability::some(os_to_string(proc.name()));
                socket.executable =
                    Availability::from_option(proc.exe().map(path_to_string), "Path unavailable");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_info_has_hostname() {
        let info = collect_system();
        assert!(!info.hostname.is_empty());
        assert!(!info.architecture.is_empty());
    }

    #[test]
    fn engine_collects_fast_without_panic() {
        let mut engine = Engine::new();
        let fast = engine.collect_fast();
        assert_eq!(fast.schema_version, SCHEMA_VERSION);
        assert!(fast.memory.total_bytes > 0);
    }
}
