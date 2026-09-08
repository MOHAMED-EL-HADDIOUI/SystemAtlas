import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type {
  AppSettings,
  ExportResult,
  HistoryPoint,
  Overview,
  SystemSnapshot,
} from "../types/system";

const isTauri = "__TAURI_INTERNALS__" in window;

export async function getOverview(): Promise<Overview> {
  if (!isTauri) {
    throw new Error(
      "SystemAtlas data is available in the desktop application.",
    );
  }
  return invoke<Overview>("get_overview");
}

export async function getSnapshot(): Promise<SystemSnapshot> {
  if (!isTauri) {
    throw new Error(
      "SystemAtlas data is available in the desktop application.",
    );
  }
  return invoke<SystemSnapshot>("get_snapshot");
}

export async function refreshSnapshot(): Promise<void> {
  if (isTauri) await invoke("refresh_snapshot");
}

export async function subscribeOverview(
  callback: (overview: Overview) => void,
): Promise<() => void> {
  if (!isTauri) return () => undefined;
  return listen<Overview>("metrics://overview", (event) =>
    callback(event.payload),
  );
}

export async function subscribeSnapshot(
  callback: (snapshot: SystemSnapshot) => void,
): Promise<() => void> {
  if (!isTauri) return () => undefined;
  return listen<SystemSnapshot>("metrics://snapshot", (event) =>
    callback(event.payload),
  );
}

export async function subscribeNavigation(
  callback: (destination: string) => void,
): Promise<() => void> {
  if (!isTauri) return () => undefined;
  return listen<string>("navigation://open", (event) =>
    callback(event.payload),
  );
}

export async function getSettings(): Promise<AppSettings> {
  return invoke<AppSettings>("get_settings");
}

export async function saveSettings(
  settings: AppSettings,
): Promise<AppSettings> {
  return invoke<AppSettings>("save_settings", { settings });
}

export async function exportReport(
  format: ExportResult["format"],
  redact: boolean,
): Promise<ExportResult> {
  return invoke<ExportResult>("export_report", { request: { format, redact } });
}

export async function getHistory(
  range: "hours24" | "days7" | "days30" | "days90" = "hours24",
): Promise<HistoryPoint[]> {
  return invoke<HistoryPoint[]>("get_history", { range });
}

export async function controlProcess(
  pid: number,
  action: "terminate" | "kill",
): Promise<void> {
  return invoke("control_process", {
    request: { pid, action, confirmed: true },
  });
}
