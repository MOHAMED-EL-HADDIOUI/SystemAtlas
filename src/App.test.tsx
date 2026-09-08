import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import App from "./App";

const data = vi.hoisted(() => ({
  overview: {
    system: {
      hostname: "atlas-host",
      osName: "Linux",
      osVersion: "1.0",
      kernel: "6.0",
      architecture: "x86_64",
      uptimeSeconds: 3660,
    },
    cpu: { logicalCores: 8, globalUsagePercent: 22, frequencyMhz: 3200 },
    memory: {
      totalBytes: 16 * 1024 ** 3,
      usedBytes: 8 * 1024 ** 3,
      usagePercent: 50,
    },
    gpu: {
      devices: [],
      capability: { supported: false, reason: "No supported GPU telemetry" },
    },
    disks: { volumes: [] },
    network: {
      aggregateRxBytesPerSec: 0,
      aggregateTxBytesPerSec: 0,
      interfaces: [],
    },
    health: {
      overall: 94,
      summary: "Healthy",
      categories: [{ id: "cpu", name: "CPU", score: 94 }],
    },
    diagnostics: { results: [] },
    topProcesses: [],
    events: [],
    monitor: { paused: false },
  },
  snapshot: {
    system: {
      hostname: "atlas-host",
      osName: "Linux",
      osVersion: "1.0",
      kernel: "6.0",
      architecture: "x86_64",
      product: { name: {}, vendor: {}, version: {}, serial: {} },
      motherboard: { name: {}, vendor: {}, version: {}, serial: {} },
      bios: { vendor: {}, version: {}, date: {} },
    },
    cpu: { brand: "Test CPU", cores: [] },
    memory: { usedBytes: 0, totalBytes: 0, usagePercent: 0, topConsumers: [] },
    gpu: { devices: [] },
    disks: { volumes: [] },
    network: { interfaces: [] },
    processes: { processes: [] },
    services: { services: [] },
    ports: { sockets: [] },
    sensors: { readings: [] },
    battery: { batteries: [] },
    software: { tools: [] },
  },
  settings: {
    schemaVersion: 1,
    theme: "dark",
    fastIntervalMs: 1000,
    normalIntervalMs: 3000,
    slowIntervalMs: 45000,
    privacyMode: false,
    redactOnExport: true,
    notificationsEnabled: false,
    startAtLogin: false,
    minimizeToTray: true,
    allowProcessControl: false,
    firstRunComplete: true,
    paused: false,
    retention: {
      rawSeconds: 1,
      mediumSeconds: 1,
      longSeconds: 1,
      dailySeconds: 1,
    },
  },
}));

vi.mock("./services/atlas", () => ({
  getOverview: vi.fn().mockResolvedValue(data.overview),
  getSnapshot: vi.fn().mockResolvedValue(data.snapshot),
  getSettings: vi.fn().mockResolvedValue(data.settings),
  refreshSnapshot: vi.fn(),
  subscribeOverview: vi.fn().mockResolvedValue(() => undefined),
  subscribeNavigation: vi.fn().mockResolvedValue(() => undefined),
  getHistory: vi.fn().mockResolvedValue([]),
  saveSettings: vi.fn().mockImplementation(async (settings) => settings),
  exportReport: vi.fn(),
  controlProcess: vi.fn(),
}));

describe("SystemAtlas application", () => {
  it("renders live overview data and navigates to settings", async () => {
    render(<App />);
    expect(await screen.findByText("LIVE SYSTEM")).toBeTruthy();
    expect(screen.getByText("atlas-host")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Settings" }));
    expect(await screen.findByText("Stored only on this device")).toBeTruthy();
  });

  it("explains local-only behavior on first launch and saves acknowledgement", async () => {
    data.settings.firstRunComplete = false;
    render(<App />);

    expect(await screen.findByRole("dialog")).toBeTruthy();
    expect(screen.getByText(/reads system information locally/)).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Start monitoring" }));
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());

    data.settings.firstRunComplete = true;
  });
});
