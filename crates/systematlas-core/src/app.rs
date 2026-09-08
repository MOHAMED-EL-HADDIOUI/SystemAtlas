//! Process-wide orchestrator: collectors, SQLite history, diagnostics, events.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::collectors::Engine;
use crate::diagnostics::{analyze, health_score};
use crate::errors::{AppError, AppResult};
use crate::models::*;
use crate::reports::export_report;
use crate::storage::{default_db_path, Store};

const EVENT_DEBOUNCE_MS: i64 = 60_000;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct OverviewBundleV1 {
    pub system: SystemInfoV1,
    pub cpu: CpuSnapshotV1,
    pub memory: MemorySnapshotV1,
    pub gpu: GpuSnapshotV1,
    pub disks: DiskSnapshotV1,
    pub network: NetworkSnapshotV1,
    pub battery: BatterySnapshotV1,
    pub sensors: SensorSnapshotV1,
    pub health: HealthScoreV1,
    pub diagnostics: DiagnosticReportV1,
    pub top_processes: Vec<ProcessInfoV1>,
    pub events: Vec<SystemEventV1>,
    pub settings: AppSettingsV1,
    pub monitor: MonitorHealthV1,
}

struct Inner {
    engine: Engine,
    store: Store,
    settings: AppSettingsV1,
    last_snapshot: Option<SystemSnapshotV1>,
    last_fast: Option<FastTelemetryV1>,
    last_report: Option<DiagnosticReportV1>,
    last_health: Option<HealthScoreV1>,
    prev_services: HashMap<String, bool>,
    prev_ports: HashSet<String>,
    prev_ifaces: HashSet<String>,
    prev_battery: Option<String>,
    last_event_at: HashMap<String, i64>,
    last_fast_at: Option<i64>,
    last_normal_at: Option<i64>,
    last_slow_at: Option<i64>,
    collector_errors: Vec<String>,
    ticks_since_prune: u32,
}

pub struct Atlas {
    inner: Mutex<Inner>,
}

impl Atlas {
    pub fn open_default() -> AppResult<Self> {
        Self::open_at(default_db_path()?)
    }

    pub fn open_at(path: impl AsRef<Path>) -> AppResult<Self> {
        let store = Store::open(path)?;
        let settings = store.load_settings().unwrap_or_default();
        Ok(Self {
            inner: Mutex::new(Inner {
                engine: Engine::new(),
                store,
                settings,
                last_snapshot: None,
                last_fast: None,
                last_report: None,
                last_health: None,
                prev_services: HashMap::new(),
                prev_ports: HashSet::new(),
                prev_ifaces: HashSet::new(),
                prev_battery: None,
                last_event_at: HashMap::new(),
                last_fast_at: None,
                last_normal_at: None,
                last_slow_at: None,
                collector_errors: Vec::new(),
                ticks_since_prune: 0,
            }),
        })
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn settings(&self) -> AppSettingsV1 {
        self.lock().settings.clone()
    }

    pub fn save_settings(&self, settings: AppSettingsV1) -> AppResult<AppSettingsV1> {
        let mut inner = self.lock();
        inner.store.save_settings(&settings)?;
        inner.settings = settings.clone();
        Ok(settings)
    }

    pub fn tick_fast(&self) -> AppResult<FastTelemetryV1> {
        let mut inner = self.lock();
        if inner.settings.paused {
            return inner
                .last_fast
                .clone()
                .ok_or_else(|| AppError::message("Monitoring is paused"));
        }
        let fast = inner.engine.collect_fast();
        let gpu = inner.last_snapshot.as_ref().and_then(|s| {
            s.gpu
                .devices
                .first()
                .and_then(|d| d.utilization_percent.value)
        });
        let disk = inner.last_snapshot.as_ref().and_then(|s| {
            s.disks
                .volumes
                .iter()
                .map(|v| v.usage_percent)
                .fold(None, |acc: Option<f32>, p| {
                    Some(acc.map_or(p, |a| a.max(p)))
                })
        });
        let point = HistoryPointV1 {
            ts: fast.collected_at,
            cpu_percent: fast.cpu.global_usage_percent,
            memory_percent: fast.memory.usage_percent,
            swap_percent: fast.memory.swap_percent,
            gpu_percent: gpu,
            disk_percent: disk,
            net_rx_bps: fast.network.aggregate_rx_bytes_per_sec,
            net_tx_bps: fast.network.aggregate_tx_bytes_per_sec,
        };
        if let Err(err) = inner.store.insert_history(&point) {
            push_error(&mut inner.collector_errors, format!("history: {err}"));
        }
        detect_fast_events(&mut inner, &fast);
        inner.last_fast = Some(fast.clone());
        inner.last_fast_at = Some(fast.collected_at);
        Ok(fast)
    }

    pub fn tick_normal(&self) -> AppResult<SystemSnapshotV1> {
        let mut inner = self.lock();
        if inner.settings.paused {
            return inner
                .last_snapshot
                .clone()
                .ok_or_else(|| AppError::message("Monitoring is paused"));
        }
        let snapshot = inner.engine.collect_snapshot();
        let report = analyze(&snapshot);
        let health = health_score(&snapshot, &report);
        detect_snapshot_events(&mut inner, &snapshot);
        inner.last_snapshot = Some(snapshot.clone());
        inner.last_report = Some(report);
        inner.last_health = Some(health);
        inner.last_normal_at = Some(snapshot.collected_at);
        inner.last_slow_at = Some(snapshot.collected_at);
        inner.ticks_since_prune += 1;
        if inner.ticks_since_prune >= 60 {
            let retention = inner.settings.retention.clone();
            if let Err(err) = inner.store.prune(&retention) {
                push_error(&mut inner.collector_errors, format!("prune: {err}"));
            }
            inner.ticks_since_prune = 0;
        }
        Ok(snapshot)
    }

    pub fn ensure_snapshot(&self) -> AppResult<SystemSnapshotV1> {
        {
            let inner = self.lock();
            if let Some(snap) = inner.last_snapshot.clone() {
                return Ok(snap);
            }
        }
        self.tick_normal()
    }

    pub fn snapshot(&self) -> AppResult<SystemSnapshotV1> {
        self.ensure_snapshot()
    }

    pub fn fast(&self) -> AppResult<FastTelemetryV1> {
        let inner = self.lock();
        if let Some(fast) = inner.last_fast.clone() {
            return Ok(fast);
        }
        drop(inner);
        self.tick_fast()
    }

    pub fn diagnostics(&self) -> AppResult<DiagnosticReportV1> {
        let snap = self.ensure_snapshot()?;
        let inner = self.lock();
        Ok(inner.last_report.clone().unwrap_or_else(|| analyze(&snap)))
    }

    pub fn health(&self) -> AppResult<HealthScoreV1> {
        let snap = self.ensure_snapshot()?;
        let report = self.diagnostics()?;
        let inner = self.lock();
        Ok(inner
            .last_health
            .clone()
            .unwrap_or_else(|| health_score(&snap, &report)))
    }

    pub fn history(&self, range: HistoryRange) -> AppResult<Vec<HistoryPointV1>> {
        self.lock().store.query_history(range)
    }

    pub fn events(&self, limit: usize) -> AppResult<Vec<SystemEventV1>> {
        self.lock().store.recent_events(limit)
    }

    pub fn export(&self, request: ExportRequestV1) -> AppResult<ExportResultV1> {
        let snap = self.ensure_snapshot()?;
        let diag = self.diagnostics()?;
        let health = self.health()?;
        Ok(export_report(snap, &diag, &health, &request))
    }

    pub fn overview(&self) -> AppResult<OverviewBundleV1> {
        let snap = self.ensure_snapshot()?;
        let mut inner = self.lock();
        if let Some(fast) = inner.last_fast.clone() {
            overlay_fast(&mut inner, &fast);
        }
        let snapshot = inner.last_snapshot.clone().unwrap_or_else(|| snap.clone());
        let report = inner
            .last_report
            .clone()
            .unwrap_or_else(|| analyze(&snapshot));
        let health = inner
            .last_health
            .clone()
            .unwrap_or_else(|| health_score(&snapshot, &report));
        let events = inner.store.recent_events(12).unwrap_or_default();
        let mut top = snapshot.processes.processes.clone();
        top.sort_by(|a, b| {
            b.cpu_percent
                .partial_cmp(&a.cpu_percent)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        top.truncate(8);
        let monitor = monitor_health(&inner);
        Ok(OverviewBundleV1 {
            system: snapshot.system.clone(),
            cpu: snapshot.cpu.clone(),
            memory: snapshot.memory.clone(),
            gpu: snapshot.gpu.clone(),
            disks: snapshot.disks.clone(),
            network: snapshot.network.clone(),
            battery: snapshot.battery.clone(),
            sensors: snapshot.sensors.clone(),
            health,
            diagnostics: report,
            top_processes: top,
            events,
            settings: inner.settings.clone(),
            monitor,
        })
    }

    pub fn monitor_health(&self) -> MonitorHealthV1 {
        let inner = self.lock();
        monitor_health(&inner)
    }

    pub fn control_process(
        &self,
        pid: u32,
        action: ProcessAction,
        confirmed: bool,
    ) -> AppResult<()> {
        let mut inner = self.lock();
        if !inner.settings.allow_process_control {
            return Err(AppError::ProcessControlDisabled);
        }
        if !confirmed {
            return Err(AppError::ConfirmationRequired(format!("process {pid}")));
        }
        inner.engine.refresh_one_process(pid);
        let Some(proc) = inner.engine.process_by_pid(pid) else {
            return Err(AppError::Unavailable(format!("PID {pid} not found")));
        };
        let ok = match action {
            ProcessAction::Terminate => proc.kill_with(sysinfo::Signal::Term).unwrap_or(false),
            ProcessAction::Kill => proc.kill(),
        };
        if !ok {
            return Err(AppError::message(format!(
                "Could not signal PID {pid}. The kernel may deny this without extra privileges."
            )));
        }
        Ok(())
    }
}

fn overlay_fast(inner: &mut Inner, fast: &FastTelemetryV1) {
    if let Some(snap) = inner.last_snapshot.as_mut() {
        snap.cpu = fast.cpu.clone();
        snap.memory = fast.memory.clone();
        snap.network = fast.network.clone();
        snap.collected_at = fast.collected_at;
    }
}

fn monitor_health(inner: &Inner) -> MonitorHealthV1 {
    let db = inner.store.database_bytes().ok();
    let pid = std::process::id();
    let (cpu, mem) = inner
        .engine
        .process_by_pid(pid)
        .map(|p| (Some(p.cpu_usage()), p.memory()))
        .unwrap_or((None, 0));
    MonitorHealthV1 {
        schema_version: SCHEMA_VERSION,
        collected_at: now_millis(),
        app_cpu_percent: match cpu {
            Some(v) => AvailabilityF32 {
                available: true,
                value: Some(v),
                reason: None,
            },
            None => AvailabilityF32 {
                available: false,
                value: None,
                reason: Some("Self process not in snapshot yet".into()),
            },
        },
        app_memory_bytes: mem,
        database_bytes: AvailabilityU64 {
            available: db.is_some(),
            value: db,
            reason: if db.is_none() {
                Some("Database size unavailable".into())
            } else {
                None
            },
        },
        last_fast_collection: inner.last_fast_at,
        last_normal_collection: inner.last_normal_at,
        last_slow_collection: inner.last_slow_at,
        collector_errors: inner.collector_errors.clone(),
        disabled_collectors: Vec::new(),
        paused: inner.settings.paused,
    }
}

fn detect_fast_events(inner: &mut Inner, fast: &FastTelemetryV1) {
    if fast.cpu.global_usage_percent >= 90.0 {
        emit(
            inner,
            "cpu-spike",
            SystemEventV1 {
                id: Uuid::new_v4().to_string(),
                collected_at: fast.collected_at,
                kind: SystemEventKind::CpuSpike,
                title: "Major CPU spike".into(),
                detail: format!("Global CPU usage is {:.0}%.", fast.cpu.global_usage_percent),
                severity: Severity::High,
                category: "cpu".into(),
            },
        );
    }
    if fast.memory.usage_percent >= 90.0 {
        emit(
            inner,
            "mem-pressure",
            SystemEventV1 {
                id: Uuid::new_v4().to_string(),
                collected_at: fast.collected_at,
                kind: SystemEventKind::MemoryPressure,
                title: "Memory pressure".into(),
                detail: format!("Memory usage is {:.0}%.", fast.memory.usage_percent),
                severity: Severity::High,
                category: "memory".into(),
            },
        );
    }
}

fn detect_snapshot_events(inner: &mut Inner, snap: &SystemSnapshotV1) {
    for vol in &snap.disks.volumes {
        if vol.usage_percent >= 90.0 {
            emit(
                inner,
                &format!("disk-{}", vol.id),
                SystemEventV1 {
                    id: Uuid::new_v4().to_string(),
                    collected_at: snap.collected_at,
                    kind: SystemEventKind::DiskPressure,
                    title: "Disk pressure".into(),
                    detail: format!("{} is {:.0}% full.", vol.mount_point, vol.usage_percent),
                    severity: Severity::High,
                    category: "storage".into(),
                },
            );
        }
    }

    let mut next_services = HashMap::new();
    for svc in &snap.services.services {
        next_services.insert(svc.id.clone(), svc.failed);
        match inner.prev_services.get(&svc.id) {
            Some(was_failed) if *was_failed && !svc.failed => emit(
                inner,
                &format!("svc-ok-{}", svc.id),
                event(
                    snap.collected_at,
                    SystemEventKind::ServiceStarted,
                    "Service recovered",
                    format!("{} is now {}.", svc.display_name, svc.status),
                    Severity::Info,
                    "services",
                ),
            ),
            Some(was_failed) if !*was_failed && svc.failed => emit(
                inner,
                &format!("svc-fail-{}", svc.id),
                event(
                    snap.collected_at,
                    SystemEventKind::ServiceFailed,
                    "Service failed",
                    format!("{} is {}.", svc.display_name, svc.status),
                    Severity::High,
                    "services",
                ),
            ),
            None if svc.failed => emit(
                inner,
                &format!("svc-fail-{}", svc.id),
                event(
                    snap.collected_at,
                    SystemEventKind::ServiceFailed,
                    "Service failed",
                    format!("{} is {}.", svc.display_name, svc.status),
                    Severity::High,
                    "services",
                ),
            ),
            _ => {}
        }
    }
    for (id, _) in inner.prev_services.clone() {
        if !next_services.contains_key(&id) {
            emit(
                inner,
                &format!("svc-stop-{id}"),
                event(
                    snap.collected_at,
                    SystemEventKind::ServiceStopped,
                    "Service disappeared",
                    format!("{id} is no longer listed."),
                    Severity::Info,
                    "services",
                ),
            );
        }
    }
    inner.prev_services = next_services;

    let mut next_ports = HashSet::new();
    for sock in snap.ports.sockets.iter().filter(|s| s.listening) {
        let key = format!(
            "{:?}:{}:{}",
            sock.protocol, sock.local_address, sock.local_port
        );
        next_ports.insert(key.clone());
        if !inner.prev_ports.is_empty() && !inner.prev_ports.contains(&key) {
            emit(
                inner,
                &format!("port-up-{key}"),
                event(
                    snap.collected_at,
                    SystemEventKind::PortAppeared,
                    "Listening port appeared",
                    format!(
                        "{} is listening on {}:{}",
                        sock.process
                            .value
                            .clone()
                            .unwrap_or_else(|| "unknown process".into()),
                        sock.local_address,
                        sock.local_port
                    ),
                    Severity::Info,
                    "network",
                ),
            );
        }
    }
    if !inner.prev_ports.is_empty() {
        for key in inner.prev_ports.clone() {
            if !next_ports.contains(&key) {
                emit(
                    inner,
                    &format!("port-down-{key}"),
                    event(
                        snap.collected_at,
                        SystemEventKind::PortDisappeared,
                        "Listening port disappeared",
                        format!("{key} is no longer listening."),
                        Severity::Info,
                        "network",
                    ),
                );
            }
        }
    }
    inner.prev_ports = next_ports;

    let next_ifaces: HashSet<String> = snap
        .network
        .interfaces
        .iter()
        .map(|i| i.name.clone())
        .collect();
    if !inner.prev_ifaces.is_empty() && inner.prev_ifaces != next_ifaces {
        emit(
            inner,
            "iface-change",
            event(
                snap.collected_at,
                SystemEventKind::NetworkInterfaceChanged,
                "Network interface changed",
                "The set of network interfaces changed.".into(),
                Severity::Low,
                "network",
            ),
        );
    }
    inner.prev_ifaces = next_ifaces;

    let battery_state = snap.battery.batteries.first().map(|b| b.state.clone());
    if inner.prev_battery.is_some() && inner.prev_battery != battery_state {
        emit(
            inner,
            "battery-state",
            event(
                snap.collected_at,
                SystemEventKind::BatteryStateChange,
                "Battery state changed",
                format!(
                    "Power state is now {}.",
                    battery_state.clone().unwrap_or_else(|| "unknown".into())
                ),
                Severity::Info,
                "battery",
            ),
        );
    }
    inner.prev_battery = battery_state;
}

fn event(
    collected_at: i64,
    kind: SystemEventKind,
    title: &str,
    detail: String,
    severity: Severity,
    category: &str,
) -> SystemEventV1 {
    SystemEventV1 {
        id: Uuid::new_v4().to_string(),
        collected_at,
        kind,
        title: title.into(),
        detail,
        severity,
        category: category.into(),
    }
}

fn emit(inner: &mut Inner, key: &str, event: SystemEventV1) {
    if let Some(prev) = inner.last_event_at.get(key) {
        if event.collected_at - prev < EVENT_DEBOUNCE_MS {
            return;
        }
    }
    inner.last_event_at.insert(key.into(), event.collected_at);
    if let Err(err) = inner.store.insert_event(&event) {
        push_error(&mut inner.collector_errors, format!("event: {err}"));
    }
}

fn push_error(errors: &mut Vec<String>, message: String) {
    errors.push(message);
    if errors.len() > 24 {
        let extra = errors.len() - 24;
        errors.drain(0..extra);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_temp_store_and_collects_fast() {
        let dir = tempfile::tempdir().unwrap();
        let atlas = Atlas::open_at(dir.path().join("t.db")).unwrap();
        let fast = atlas.tick_fast().unwrap();
        assert_eq!(fast.schema_version, SCHEMA_VERSION);
        assert!(fast.memory.total_bytes > 0);
        let settings = atlas.settings();
        assert!(!settings.privacy_mode);
    }
}
