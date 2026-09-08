export type Availability<T> = {
  available: boolean;
  value: T | null;
  reason: string | null;
};

export type CpuSnapshot = {
  brand: string;
  logicalCores: number;
  globalUsagePercent: number;
  frequencyMhz: number;
  temperatureC: Availability<number>;
  status: string;
};

export type MemorySnapshot = {
  totalBytes: number;
  usedBytes: number;
  usagePercent: number;
  swapPercent: number;
  status: string;
  topConsumers: Array<{ pid: number; name: string; memoryBytes: number }>;
};

export type GpuSnapshot = {
  devices: Array<{
    model: string;
    vendor: string;
    utilizationPercent: Availability<number>;
    temperatureC: Availability<number>;
    vramUsedBytes: Availability<number>;
    vramTotalBytes: Availability<number>;
  }>;
  capability: { supported: boolean; reason: string | null };
};

export type DiskSnapshot = {
  volumes: Array<{
    id: string;
    mountPoint: string;
    device: string;
    totalBytes: number;
    usedBytes: number;
    usagePercent: number;
    status: string;
  }>;
};

export type NetworkSnapshot = {
  aggregateRxBytesPerSec: number;
  aggregateTxBytesPerSec: number;
  interfaces: Array<{ name: string; state: string; ipv4: string[]; rxBytesPerSec: number; txBytesPerSec: number }>;
};

export type Process = { pid: number; name: string; cpuPercent: number; memoryBytes: number; status: string };
export type SystemEvent = { id: string; collectedAt: number; severity: string; title: string; detail: string };
export type Finding = { id: string; severity: string; title: string; description: string; recommendation: string };

export type Overview = {
  system: { hostname: string; osName: string; osVersion: string; kernel: string; architecture: string; uptimeSeconds: number };
  cpu: CpuSnapshot;
  memory: MemorySnapshot;
  gpu: GpuSnapshot;
  disks: DiskSnapshot;
  network: NetworkSnapshot;
  health: { overall: number; summary: string; categories: Array<{ id: string; name: string; score: number }> };
  diagnostics: { results: Finding[] };
  topProcesses: Process[];
  events: SystemEvent[];
  monitor: { paused: boolean };
};

export type AppSettings = {
  schemaVersion: number;
  theme: "system" | "dark" | "light";
  fastIntervalMs: number;
  normalIntervalMs: number;
  slowIntervalMs: number;
  privacyMode: boolean;
  redactOnExport: boolean;
  notificationsEnabled: boolean;
  startAtLogin: boolean;
  minimizeToTray: boolean;
  allowProcessControl: boolean;
  firstRunComplete: boolean;
  paused: boolean;
  retention: { rawSeconds: number; mediumSeconds: number; longSeconds: number; dailySeconds: number };
};

export type ExportResult = { format: "json" | "markdown" | "csv"; filename: string; content: string; redacted: boolean };
export type HistoryPoint = { ts: number; cpuPercent: number; memoryPercent: number; swapPercent: number; gpuPercent: number | null; diskPercent: number | null; netRxBps: number; netTxBps: number };

export type SystemSnapshot = {
  collectedAt: number;
  system: {
    hostname: string;
    osName: string;
    osVersion: string;
    kernel: string;
    architecture: string;
    uptimeSeconds: number;
    motherboard: {
      name: Availability<string>;
      vendor: Availability<string>;
      version: Availability<string>;
      serial: Availability<string>;
    };
    bios: {
      vendor: Availability<string>;
      version: Availability<string>;
      date: Availability<string>;
    };
    product: {
      name: Availability<string>;
      vendor: Availability<string>;
      version: Availability<string>;
      serial: Availability<string>;
    };
  };
  cpu: CpuSnapshot & { cores: Array<{ name: string; usagePercent: number; frequencyMhz: number }> };
  memory: MemorySnapshot & { cachedBytes: Availability<number> };
  gpu: GpuSnapshot;
  disks: DiskSnapshot & { collectedAt?: number };
  network: NetworkSnapshot & {
    collectedAt?: number;
    defaultRoute: Availability<string>;
    dnsServers: Availability<string[]>;
  };
  processes: {
    collectedAt: number;
    count: number;
    processes: Array<{
      pid: number;
      parentPid: Availability<number>;
      name: string;
      exePath: Availability<string>;
      user: Availability<string>;
      cpuPercent: number;
      memoryBytes: number;
      virtualMemoryBytes: number;
      diskReadBytes: number;
      diskWriteBytes: number;
      status: string;
      startTimeUnix: number;
      command: Availability<string>;
    }>;
  };
  services: {
    collectedAt: number;
    services: Array<{
      id: string;
      name: string;
      displayName: string;
      status: string;
      startup: Availability<string>;
      pid: Availability<number>;
      executable: Availability<string>;
      description: Availability<string>;
      failed: boolean;
    }>;
    failedCount: number;
    capability: { supported: boolean; reason: string | null };
  };
  ports: {
    collectedAt: number;
    sockets: Array<{
      protocol: "tcp" | "udp";
      localAddress: string;
      localPort: number;
      remoteAddress: string;
      remotePort: number;
      state: string;
      pid: Availability<number>;
      process: Availability<string>;
      executable: Availability<string>;
      scope: "localhost" | "lan" | "public" | "unspecified" | "unknown";
      listening: boolean;
    }>;
    listeningCount: number;
    establishedCount: number;
    capability: { supported: boolean; reason: string | null };
  };
  sensors: {
    collectedAt: number;
    readings: Array<{
      id: string;
      label: string;
      kind: string;
      value: number;
      unit: string;
      max: Availability<number>;
      critical: Availability<number>;
    }>;
    capability: { supported: boolean; reason: string | null };
  };
  battery: {
    collectedAt: number;
    batteries: Array<{
      vendor: Availability<string>;
      model: Availability<string>;
      percent: number;
      state: string;
      healthPercent: Availability<number>;
      cycleCount: Availability<number>;
      voltageV: Availability<number>;
      energyRateW: Availability<number>;
      timeToEmptySeconds: Availability<number>;
      timeToFullSeconds: Availability<number>;
      powerSource: string;
    }>;
    capability: { supported: boolean; reason: string | null };
  };
  software: {
    collectedAt: number;
    tools: Array<{
      id: string;
      name: string;
      category: string;
      version: Availability<string>;
      path: Availability<string>;
      status: string;
      source: string;
      notes: Availability<string>;
    }>;
  };
};
