use std::sync::Arc;
use std::thread;
use std::time::Duration;

use serde::Deserialize;
use systematlas_core::{
    AppSettingsV1, Atlas, ExportRequestV1, HistoryRange, ProcessAction, APP_NAME,
};
use tauri::{
    menu::{MenuBuilder, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, State, WindowEvent,
};

pub struct AppState {
    pub atlas: Arc<Atlas>,
}

#[tauri::command]
fn get_overview(state: State<AppState>) -> Result<systematlas_core::OverviewBundleV1, String> {
    state.atlas.overview().map_err(|e| e.to_string())
}

#[tauri::command]
fn get_system_info(state: State<AppState>) -> Result<systematlas_core::SystemInfoV1, String> {
    state
        .atlas
        .snapshot()
        .map(|s| s.system)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_cpu_snapshot(state: State<AppState>) -> Result<systematlas_core::CpuSnapshotV1, String> {
    state.atlas.fast().map(|f| f.cpu).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_memory_snapshot(
    state: State<AppState>,
) -> Result<systematlas_core::MemorySnapshotV1, String> {
    state
        .atlas
        .fast()
        .map(|f| f.memory)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_gpu_snapshot(state: State<AppState>) -> Result<systematlas_core::GpuSnapshotV1, String> {
    state
        .atlas
        .snapshot()
        .map(|s| s.gpu)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_disk_snapshot(state: State<AppState>) -> Result<systematlas_core::DiskSnapshotV1, String> {
    state
        .atlas
        .snapshot()
        .map(|s| s.disks)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_network_snapshot(
    state: State<AppState>,
) -> Result<systematlas_core::NetworkSnapshotV1, String> {
    state
        .atlas
        .fast()
        .map(|f| f.network)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_process_snapshot(
    state: State<AppState>,
) -> Result<systematlas_core::ProcessSnapshotV1, String> {
    state
        .atlas
        .snapshot()
        .map(|s| s.processes)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_services(state: State<AppState>) -> Result<systematlas_core::ServiceSnapshotV1, String> {
    state
        .atlas
        .snapshot()
        .map(|s| s.services)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_listening_ports(state: State<AppState>) -> Result<systematlas_core::PortSnapshotV1, String> {
    state
        .atlas
        .snapshot()
        .map(|s| s.ports)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_connections(state: State<AppState>) -> Result<systematlas_core::PortSnapshotV1, String> {
    get_listening_ports(state)
}

#[tauri::command]
fn get_software(state: State<AppState>) -> Result<systematlas_core::SoftwareSnapshotV1, String> {
    state
        .atlas
        .snapshot()
        .map(|s| s.software)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_battery(state: State<AppState>) -> Result<systematlas_core::BatterySnapshotV1, String> {
    state
        .atlas
        .snapshot()
        .map(|s| s.battery)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_sensors(state: State<AppState>) -> Result<systematlas_core::SensorSnapshotV1, String> {
    state
        .atlas
        .snapshot()
        .map(|s| s.sensors)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_snapshot(state: State<AppState>) -> Result<systematlas_core::SystemSnapshotV1, String> {
    state.atlas.snapshot().map_err(|e| e.to_string())
}

#[tauri::command]
fn refresh_snapshot(state: State<AppState>) -> Result<systematlas_core::SystemSnapshotV1, String> {
    state.atlas.tick_normal().map_err(|e| e.to_string())
}

#[tauri::command]
fn get_fast_telemetry(state: State<AppState>) -> Result<systematlas_core::FastTelemetryV1, String> {
    state.atlas.fast().map_err(|e| e.to_string())
}

#[tauri::command]
fn get_diagnostics(state: State<AppState>) -> Result<systematlas_core::DiagnosticReportV1, String> {
    state.atlas.diagnostics().map_err(|e| e.to_string())
}

#[tauri::command]
fn get_health(state: State<AppState>) -> Result<systematlas_core::HealthScoreV1, String> {
    state.atlas.health().map_err(|e| e.to_string())
}

#[tauri::command]
fn get_history(
    state: State<AppState>,
    range: HistoryRange,
) -> Result<Vec<systematlas_core::HistoryPointV1>, String> {
    state.atlas.history(range).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_events(
    state: State<AppState>,
    limit: Option<usize>,
) -> Result<Vec<systematlas_core::SystemEventV1>, String> {
    state
        .atlas
        .events(limit.unwrap_or(50))
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_settings(state: State<AppState>) -> Result<AppSettingsV1, String> {
    Ok(state.atlas.settings())
}

#[tauri::command]
fn save_settings(state: State<AppState>, settings: AppSettingsV1) -> Result<AppSettingsV1, String> {
    state
        .atlas
        .save_settings(settings)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn export_report(
    state: State<AppState>,
    request: ExportRequestV1,
) -> Result<systematlas_core::ExportResultV1, String> {
    state.atlas.export(request).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_monitor_health(state: State<AppState>) -> Result<systematlas_core::MonitorHealthV1, String> {
    Ok(state.atlas.monitor_health())
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProcessControlRequest {
    pid: u32,
    action: ProcessAction,
    confirmed: bool,
}

#[tauri::command]
fn control_process(state: State<AppState>, request: ProcessControlRequest) -> Result<(), String> {
    state
        .atlas
        .control_process(request.pid, request.action, request.confirmed)
        .map_err(|e| e.to_string())
}

fn spawn_collectors(handle: AppHandle, atlas: Arc<Atlas>) {
    thread::spawn(move || {
        let mut elapsed_ms: u64 = 0;
        loop {
            let settings = atlas.settings();
            let fast_ms = settings.fast_interval_ms.max(500);
            let normal_ms = settings.normal_interval_ms.max(fast_ms);
            if !settings.paused {
                if let Ok(fast) = atlas.tick_fast() {
                    let _ = handle.emit("metrics://fast", &fast);
                    if let Some(tray) = handle.tray_by_id("systematlas-tray") {
                        let _ = tray.set_tooltip(Some(format!(
                            "SystemAtlas · CPU {:.0}% · RAM {:.0}%",
                            fast.cpu.global_usage_percent, fast.memory.usage_percent
                        )));
                    }
                }
                if elapsed_ms == 0 || elapsed_ms % normal_ms < fast_ms {
                    if let Ok(snap) = atlas.tick_normal() {
                        let _ = handle.emit("metrics://snapshot", &snap);
                        if let Ok(overview) = atlas.overview() {
                            let _ = handle.emit("metrics://overview", &overview);
                        }
                    }
                }
            }
            elapsed_ms = elapsed_ms.saturating_add(fast_ms);
            thread::sleep(Duration::from_millis(fast_ms));
        }
    });
}

fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn install_tray(app: &tauri::App) -> tauri::Result<()> {
    let toggle_monitoring = MenuItem::with_id(
        app,
        "toggle-monitoring",
        "Pause monitoring",
        true,
        None::<&str>,
    )?;
    let menu = MenuBuilder::new(app)
        .text("open", "Open SystemAtlas")
        .item(&toggle_monitoring)
        .text("diagnostics", "Open diagnostics")
        .separator()
        .text("quit", "Quit SystemAtlas")
        .build()?;
    let icon = app.default_window_icon().cloned();
    let toggle_monitoring_for_event = toggle_monitoring.clone();

    let mut builder = TrayIconBuilder::with_id("systematlas-tray")
        .menu(&menu)
        .tooltip(APP_NAME)
        .show_menu_on_left_click(false)
        .on_menu_event(move |app, event| match event.id().as_ref() {
            "open" => show_main_window(app),
            "toggle-monitoring" => {
                let state = app.state::<AppState>();
                let mut settings = state.atlas.settings();
                settings.paused = !settings.paused;
                if state.atlas.save_settings(settings.clone()).is_ok() {
                    let label = if settings.paused {
                        "Resume monitoring"
                    } else {
                        "Pause monitoring"
                    };
                    let _ = toggle_monitoring_for_event.set_text(label);
                }
            }
            "diagnostics" => {
                show_main_window(app);
                let _ = app.emit("navigation://open", "diagnostics");
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle());
            }
        });
    if let Some(icon) = icon {
        builder = builder.icon(icon);
    }
    builder.build(app)?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let _ = tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .try_init();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let atlas = Arc::new(Atlas::open_default().map_err(|e| e.to_string())?);
            let _ = atlas.tick_fast();
            let _ = atlas.tick_normal();
            spawn_collectors(app.handle().clone(), atlas.clone());
            app.manage(AppState { atlas });
            install_tray(app)?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let state = window.state::<AppState>();
                if state.atlas.settings().minimize_to_tray {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_overview,
            get_system_info,
            get_cpu_snapshot,
            get_memory_snapshot,
            get_gpu_snapshot,
            get_disk_snapshot,
            get_network_snapshot,
            get_process_snapshot,
            get_services,
            get_listening_ports,
            get_connections,
            get_software,
            get_battery,
            get_sensors,
            get_snapshot,
            refresh_snapshot,
            get_fast_telemetry,
            get_diagnostics,
            get_health,
            get_history,
            get_events,
            get_settings,
            save_settings,
            export_report,
            get_monitor_health,
            control_process,
        ])
        .run(tauri::generate_context!())
        .unwrap_or_else(|err| panic!("{APP_NAME} failed to start: {err}"));
}
