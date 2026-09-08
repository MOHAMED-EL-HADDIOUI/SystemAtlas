import { useCallback, useEffect, useMemo, useState } from "react";
import {
  Activity,
  AlertTriangle,
  BarChart3,
  Battery,
  Boxes,
  Code2,
  Cpu,
  Download,
  FileText,
  Gauge,
  HardDrive,
  History,
  Laptop,
  MemoryStick,
  Network,
  RefreshCw,
  Router,
  Settings as SettingsIcon,
  ShieldCheck,
  SlidersHorizontal,
  Terminal,
  Wifi,
  Thermometer,
} from "lucide-react";
import {
  Area,
  AreaChart,
  CartesianGrid,
  ResponsiveContainer,
  Tooltip,
  XAxis,
  YAxis,
} from "recharts";
import "./App.css";
import {
  controlProcess,
  exportReport,
  getHistory,
  getOverview,
  getSettings,
  getSnapshot,
  refreshSnapshot,
  saveSettings,
  subscribeNavigation,
  subscribeOverview,
} from "./services/atlas";
import type {
  AppSettings,
  ExportResult,
  HistoryPoint,
  Overview,
  SystemSnapshot,
} from "./types/system";

type Page =
  | "Overview"
  | "Hardware"
  | "CPU"
  | "GPU"
  | "Memory"
  | "Storage"
  | "Processes"
  | "Network"
  | "Ports"
  | "Services"
  | "Software"
  | "Developer Environment"
  | "Sensors"
  | "Battery"
  | "Diagnostics"
  | "History"
  | "Reports"
  | "Settings";
const nav: Array<[Page, typeof Gauge]> = [
  ["Overview", Gauge],
  ["Hardware", Laptop],
  ["CPU", Cpu],
  ["GPU", Activity],
  ["Memory", MemoryStick],
  ["Storage", HardDrive],
  ["Processes", Activity],
  ["Network", Wifi],
  ["Ports", Router],
  ["Services", Boxes],
  ["Software", Terminal],
  ["Developer Environment", Code2],
  ["Sensors", Thermometer],
  ["Battery", Battery],
  ["Diagnostics", ShieldCheck],
  ["History", History],
  ["Reports", FileText],
  ["Settings", SettingsIcon],
];

const bytes = (value: number) => {
  if (!Number.isFinite(value)) return "—";
  const units = ["B", "KB", "MB", "GB", "TB"];
  const index = value
    ? Math.min(Math.floor(Math.log(value) / Math.log(1024)), units.length - 1)
    : 0;
  return `${(value / 1024 ** index).toFixed(index > 1 ? 1 : 0)} ${units[index]}`;
};
const rate = (value: number) => `${bytes(value)}/s`;
const percent = (value: number) => `${Math.round(value)}%`;
const uptime = (seconds: number) => {
  const days = Math.floor(seconds / 86400);
  const hours = Math.floor((seconds % 86400) / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);
  return `${days ? `${days}d ` : ""}${hours}h ${minutes}m`;
};
const severityClass = (severity: string) =>
  severity === "critical" || severity === "high"
    ? "danger"
    : severity === "medium" || severity === "warning"
      ? "warning"
      : "";

function Meter({ value }: { value: number }) {
  return (
    <div className="meter" aria-label={`${percent(value)} utilization`}>
      <span
        className={value >= 90 ? "danger" : value >= 75 ? "warning" : ""}
        style={{ width: `${Math.max(0, Math.min(value, 100))}%` }}
      />
    </div>
  );
}
function MetricCard({
  title,
  value,
  detail,
  icon: Icon,
  usage,
}: {
  title: string;
  value: string;
  detail: string;
  icon: typeof Cpu;
  usage: number;
}) {
  return (
    <article className="metric-card">
      <div className="metric-heading">
        <span>{title}</span>
        <Icon size={16} />
      </div>
      <strong>{value}</strong>
      <Meter value={usage} />
      <p>{detail}</p>
    </article>
  );
}

function OverviewPage({
  overview,
  setPage,
}: {
  overview: Overview;
  setPage: (page: Page) => void;
}) {
  const gpu = overview.gpu.devices[0];
  const diskUsage = overview.disks.volumes.length
    ? Math.max(...overview.disks.volumes.map((disk) => disk.usagePercent))
    : 0;
  return (
    <>
      <section className="system-summary">
        <div>
          <span className="live-dot" />
          LIVE SYSTEM
        </div>
        <p>
          {overview.system.osName} {overview.system.osVersion} ·{" "}
          {overview.system.architecture} · {overview.system.kernel}
        </p>
        <strong
          className={`health-score ${overview.health.overall < 70 ? "danger" : ""}`}
        >
          {overview.health.overall}
          <small>/ 100 health</small>
        </strong>
      </section>
      <section className="metric-grid">
        <MetricCard
          title="CPU"
          icon={Cpu}
          value={percent(overview.cpu.globalUsagePercent)}
          usage={overview.cpu.globalUsagePercent}
          detail={`${overview.cpu.logicalCores} logical cores · ${overview.cpu.frequencyMhz} MHz`}
        />
        <MetricCard
          title="Memory"
          icon={MemoryStick}
          value={percent(overview.memory.usagePercent)}
          usage={overview.memory.usagePercent}
          detail={`${bytes(overview.memory.usedBytes)} of ${bytes(overview.memory.totalBytes)}`}
        />
        <MetricCard
          title="GPU"
          icon={Activity}
          value={
            gpu?.utilizationPercent.value == null
              ? "Unavailable"
              : percent(gpu.utilizationPercent.value)
          }
          usage={gpu?.utilizationPercent.value ?? 0}
          detail={
            gpu
              ? `${gpu.vendor} · ${gpu.model}`
              : (overview.gpu.capability.reason ?? "No GPU telemetry")
          }
        />
        <MetricCard
          title="Storage"
          icon={HardDrive}
          value={percent(diskUsage)}
          usage={diskUsage}
          detail={`${overview.disks.volumes.length} mounted volume${overview.disks.volumes.length === 1 ? "" : "s"}`}
        />
      </section>
      <section className="dashboard-grid">
        <article className="panel">
          <header>
            <h2>
              <ShieldCheck size={17} />
              System health
            </h2>
            <button
              className="text-button"
              onClick={() => setPage("Diagnostics")}
            >
              Review diagnostics
            </button>
          </header>
          <div className="category-list">
            {overview.health.categories.map((category) => (
              <div key={category.id}>
                <span>{category.name}</span>
                <Meter value={category.score} />
                <strong>{category.score}</strong>
              </div>
            ))}
          </div>
        </article>
        <article className="panel">
          <header>
            <h2>
              <Network size={17} />
              Network activity
            </h2>
            <button className="text-button" onClick={() => setPage("Network")}>
              Inspect network
            </button>
          </header>
          <div className="network-numbers">
            <div>
              <span>Receiving</span>
              <strong>{rate(overview.network.aggregateRxBytesPerSec)}</strong>
            </div>
            <div>
              <span>Sending</span>
              <strong>{rate(overview.network.aggregateTxBytesPerSec)}</strong>
            </div>
          </div>
          <div className="interface-list">
            {overview.network.interfaces.slice(0, 3).map((item) => (
              <p key={item.name}>
                <span>
                  {item.name}
                  <small>{item.ipv4.join(", ") || item.state}</small>
                </span>
                <small>
                  {rate(item.rxBytesPerSec)} ↓ · {rate(item.txBytesPerSec)} ↑
                </small>
              </p>
            ))}
          </div>
        </article>
        <article className="panel">
          <header>
            <h2>
              <Activity size={17} />
              Top processes
            </h2>
            <button
              className="text-button"
              onClick={() => setPage("Processes")}
            >
              View all
            </button>
          </header>
          <div className="process-list">
            {overview.topProcesses.slice(0, 5).map((process) => (
              <div key={process.pid}>
                <span>
                  <b>{process.name}</b>
                  <small>
                    PID {process.pid} · {process.status}
                  </small>
                </span>
                <strong>
                  {percent(process.cpuPercent)}
                  <small>{bytes(process.memoryBytes)}</small>
                </strong>
              </div>
            ))}
          </div>
        </article>
        <article className="panel">
          <header>
            <h2>
              <AlertTriangle size={17} />
              Active problems
            </h2>
            <button
              className="text-button"
              onClick={() => setPage("Diagnostics")}
            >
              Details
            </button>
          </header>
          {overview.diagnostics.results.length ? (
            <div className="finding-list">
              {overview.diagnostics.results.slice(0, 4).map((finding) => (
                <div key={finding.id}>
                  <b className={severityClass(finding.severity)}>
                    {finding.severity}
                  </b>
                  <span>{finding.title}</span>
                </div>
              ))}
            </div>
          ) : (
            <p className="empty">
              No active diagnostics. Your system looks healthy.
            </p>
          )}
        </article>
        <article className="panel">
          <header>
            <h2>
              <History size={17} />
              Recent events
            </h2>
          </header>
          {overview.events.length ? (
            <div className="event-list">
              {overview.events.slice(0, 5).map((event) => (
                <div key={event.id}>
                  <i className={severityClass(event.severity)} />
                  <span>
                    <b>{event.title}</b>
                    <small>{event.detail}</small>
                  </span>
                </div>
              ))}
            </div>
          ) : (
            <p className="empty">
              Events will appear here when meaningful system changes are
              detected.
            </p>
          )}
        </article>
      </section>
    </>
  );
}

function ResourcePage({
  page,
  snapshot,
  processControlEnabled,
  onProcessAction,
}: {
  page: Page;
  snapshot: SystemSnapshot;
  processControlEnabled: boolean;
  onProcessAction: (pid: number, action: "terminate" | "kill") => void;
}) {
  const rows: string[][] = useMemo(() => {
    if (page === "Hardware")
      return [
        [
          "System",
          snapshot.system.product.name.value ?? snapshot.system.hostname,
          `${snapshot.system.osName} ${snapshot.system.osVersion}`,
          snapshot.system.architecture,
        ],
        [
          "Motherboard",
          snapshot.system.motherboard.name.value ?? "Unavailable",
          snapshot.system.motherboard.vendor.value ?? "No vendor data",
          snapshot.system.bios.version.value ?? "BIOS unavailable",
        ],
        ...snapshot.gpu.devices.map((gpu) => [
          "GPU",
          gpu.model,
          gpu.vendor,
          gpu.utilizationPercent.value == null
            ? "Telemetry unavailable"
            : `${percent(gpu.utilizationPercent.value)} utilization`,
        ]),
      ];
    if (page === "CPU")
      return snapshot.cpu.cores.map((core, index) => [
        core.name || `Core ${index + 1}`,
        percent(core.usagePercent),
        `${core.frequencyMhz} MHz`,
        snapshot.cpu.brand,
      ]);
    if (page === "GPU")
      return snapshot.gpu.devices.map((gpu) => [
        gpu.model,
        gpu.vendor,
        gpu.utilizationPercent.value == null
          ? "Utilization unavailable"
          : `${percent(gpu.utilizationPercent.value)} utilization`,
        gpu.temperatureC.value == null
          ? "Temperature unavailable"
          : `${gpu.temperatureC.value.toFixed(1)} °C`,
      ]);
    if (page === "Memory")
      return [
        [
          "Physical memory",
          bytes(snapshot.memory.usedBytes),
          `${bytes(snapshot.memory.totalBytes)} total`,
          percent(snapshot.memory.usagePercent),
        ],
        ...snapshot.memory.topConsumers.map((item) => [
          item.name,
          bytes(item.memoryBytes),
          `PID ${item.pid}`,
          "Top consumer",
        ]),
      ];
    if (page === "Storage")
      return snapshot.disks.volumes.map((disk) => [
        disk.mountPoint,
        `${bytes(disk.usedBytes)} used`,
        `${bytes(disk.totalBytes)} total`,
        percent(disk.usagePercent),
      ]);
    if (page === "Processes")
      return snapshot.processes.processes.map((item) => [
        item.name,
        `PID ${item.pid}`,
        `${percent(item.cpuPercent)} CPU`,
        bytes(item.memoryBytes),
      ]);
    if (page === "Network")
      return snapshot.network.interfaces.map((item) => [
        item.name,
        item.state,
        item.ipv4.join(", ") || "No IPv4 address",
        `${rate(item.rxBytesPerSec)} ↓ · ${rate(item.txBytesPerSec)} ↑`,
      ]);
    if (page === "Ports")
      return snapshot.ports.sockets.map((item) => [
        `${item.protocol.toUpperCase()} :${item.localPort}`,
        item.listening ? "Listening" : item.state,
        item.process.value ?? "Unknown process",
        item.scope,
      ]);
    if (page === "Services")
      return snapshot.services.services.map((item) => [
        item.displayName || item.name,
        item.status,
        item.startup.value ?? "Startup unknown",
        item.failed ? "Failed" : "Healthy",
      ]);
    if (page === "Sensors")
      return snapshot.sensors.readings.map((sensor) => [
        sensor.label,
        `${sensor.value.toFixed(1)} ${sensor.unit}`,
        sensor.max.value == null
          ? "Maximum unavailable"
          : `Maximum ${sensor.max.value.toFixed(1)} ${sensor.unit}`,
        sensor.kind,
      ]);
    if (page === "Battery")
      return snapshot.battery.batteries.map((battery, index) => [
        battery.model.value ?? `Battery ${index + 1}`,
        `${percent(battery.percent)} · ${battery.state}`,
        battery.healthPercent.value == null
          ? "Health unavailable"
          : `${percent(battery.healthPercent.value)} health`,
        battery.powerSource,
      ]);
    if (page === "Developer Environment")
      return snapshot.software.tools
        .filter((item) =>
          [
            "language",
            "runtime",
            "packageManager",
            "container",
            "virtualization",
            "cloudCli",
            "editor",
            "vcs",
            "database",
          ].includes(item.category),
        )
        .map((item) => [
          item.name,
          item.category,
          item.version.value ?? "Version unavailable",
          item.path.value ?? item.source,
        ]);
    return snapshot.software.tools.map((item) => [
      item.name,
      item.category,
      item.version.value ?? "Version unavailable",
      item.path.value ?? item.source,
    ]);
  }, [page, snapshot]);
  const title = page === "Hardware" ? "Hardware inventory" : page;
  return (
    <article className="panel resource-layout">
      <header>
        <h2>{title}</h2>
        <span className="panel-copy">
          {rows.length} item{rows.length === 1 ? "" : "s"}
        </span>
      </header>
      {rows.length ? (
        rows.map(([name, detail, meta, status], index) => {
          const process =
            page === "Processes"
              ? snapshot.processes.processes[index]
              : undefined;
          return (
            <div className="resource-row" key={`${name}-${index}`}>
              <span>
                <b>{name}</b>
                <small>{meta}</small>
              </span>
              <span>{detail}</span>
              <strong>{status}</strong>
              {process && processControlEnabled && (
                <button
                  className="text-button process-action"
                  onClick={() => onProcessAction(process.pid, "terminate")}
                >
                  Terminate
                </button>
              )}
            </div>
          );
        })
      ) : (
        <p className="empty">
          No {page.toLowerCase()} data is available on this system yet.
        </p>
      )}
    </article>
  );
}

function DiagnosticsPage({ overview }: { overview: Overview }) {
  return (
    <article className="panel">
      <header>
        <h2>
          <ShieldCheck size={17} />
          Diagnostics
        </h2>
        <span className="panel-copy">Explainable local checks</span>
      </header>
      {overview.diagnostics.results.length ? (
        <div className="diagnostic-list">
          {overview.diagnostics.results.map((item) => (
            <article key={item.id}>
              <b className={severityClass(item.severity)}>{item.severity}</b>
              <div>
                <h3>{item.title}</h3>
                <p>{item.description}</p>
                <small>Recommendation: {item.recommendation}</small>
              </div>
            </article>
          ))}
        </div>
      ) : (
        <p className="empty">No diagnostics need your attention right now.</p>
      )}
    </article>
  );
}

function HistoryPage({
  history,
  range,
  setRange,
}: {
  history: HistoryPoint[];
  range: "hours24" | "days7" | "days30" | "days90";
  setRange: (range: "hours24" | "days7" | "days30" | "days90") => void;
}) {
  const latest = history[history.length - 1];
  const average = (
    key: keyof Pick<
      HistoryPoint,
      "cpuPercent" | "memoryPercent" | "swapPercent"
    >,
  ) =>
    history.length
      ? history.reduce((sum, point) => sum + point[key], 0) / history.length
      : 0;
  const chartData = history.map((point) => ({
    ...point,
    label: new Date(point.ts).toLocaleTimeString([], {
      hour: "2-digit",
      minute: "2-digit",
    }),
  }));
  return (
    <article className="panel">
      <header>
        <h2>
          <BarChart3 size={17} />
          Metric history
        </h2>
        <select
          aria-label="History range"
          value={range}
          onChange={(event) => setRange(event.target.value as typeof range)}
        >
          <option value="hours24">Last 24 hours</option>
          <option value="days7">Last 7 days</option>
          <option value="days30">Last 30 days</option>
          <option value="days90">Last 90 days</option>
        </select>
      </header>
      <div className="history-summary">
        <div>
          <span>Samples</span>
          <strong>{history.length}</strong>
        </div>
        <div>
          <span>Avg. CPU</span>
          <strong>{percent(average("cpuPercent"))}</strong>
        </div>
        <div>
          <span>Avg. memory</span>
          <strong>{percent(average("memoryPercent"))}</strong>
        </div>
        <div>
          <span>Latest network</span>
          <strong>
            {latest ? rate(latest.netRxBps + latest.netTxBps) : "—"}
          </strong>
        </div>
      </div>
      {history.length > 1 && (
        <div
          className="history-chart"
          aria-label="CPU and memory history chart"
        >
          <ResponsiveContainer width="100%" height="100%">
            <AreaChart
              data={chartData}
              margin={{ top: 12, right: 8, left: -22, bottom: 0 }}
            >
              <defs>
                <linearGradient id="cpuFill" x1="0" x2="0" y1="0" y2="1">
                  <stop offset="5%" stopColor="#60a5fa" stopOpacity={0.35} />
                  <stop offset="95%" stopColor="#60a5fa" stopOpacity={0} />
                </linearGradient>
                <linearGradient id="memoryFill" x1="0" x2="0" y1="0" y2="1">
                  <stop offset="5%" stopColor="#4ade80" stopOpacity={0.28} />
                  <stop offset="95%" stopColor="#4ade80" stopOpacity={0} />
                </linearGradient>
              </defs>
              <CartesianGrid stroke="#22334d" strokeDasharray="3 3" />
              <XAxis
                dataKey="label"
                minTickGap={42}
                stroke="#8293a7"
                tick={{ fontSize: 11 }}
              />
              <YAxis
                domain={[0, 100]}
                stroke="#8293a7"
                tick={{ fontSize: 11 }}
                unit="%"
              />
              <Tooltip
                contentStyle={{
                  background: "#0c1728",
                  border: "1px solid #29405f",
                  borderRadius: 8,
                }}
              formatter={(value) => `${Math.round(Number(value))}%`}
              />
              <Area
                type="monotone"
                dataKey="cpuPercent"
                name="CPU"
                stroke="#60a5fa"
                fill="url(#cpuFill)"
                strokeWidth={2}
              />
              <Area
                type="monotone"
                dataKey="memoryPercent"
                name="Memory"
                stroke="#4ade80"
                fill="url(#memoryFill)"
                strokeWidth={2}
              />
            </AreaChart>
          </ResponsiveContainer>
        </div>
      )}
      <p className="empty">
        {history.length
          ? "Historical data is stored locally and follows your retention settings."
          : "There are no samples for this period yet. Keep SystemAtlas running to build local history."}
      </p>
    </article>
  );
}

function ReportsPage({ settings }: { settings: AppSettings }) {
  const [format, setFormat] = useState<ExportResult["format"]>("markdown");
  const [result, setResult] = useState<ExportResult | null>(null);
  const [busy, setBusy] = useState(false);
  const create = async () => {
    setBusy(true);
    try {
      setResult(await exportReport(format, settings.redactOnExport));
    } finally {
      setBusy(false);
    }
  };
  return (
    <article className="panel">
      <header>
        <h2>
          <FileText size={17} />
          Local report export
        </h2>
        <span className="panel-copy">
          Sensitive fields{" "}
          {settings.redactOnExport ? "will be redacted" : "will be included"}
        </span>
      </header>
      <div className="report-actions">
        <select
          aria-label="Report format"
          value={format}
          onChange={(event) =>
            setFormat(event.target.value as ExportResult["format"])
          }
        >
          <option value="markdown">Markdown</option>
          <option value="json">JSON</option>
          <option value="csv">CSV</option>
        </select>
        <button className="button primary" disabled={busy} onClick={create}>
          <Download size={15} />
          {busy ? "Generating…" : "Generate report"}
        </button>
      </div>
      {result && (
        <>
          <p className="panel-copy">
            {result.filename} · {result.redacted ? "redacted" : "unredacted"}
          </p>
          <pre className="report-output">{result.content}</pre>
        </>
      )}
    </article>
  );
}

function SettingsPage({
  settings,
  update,
}: {
  settings: AppSettings;
  update: (next: AppSettings) => Promise<void>;
}) {
  const toggle = (key: keyof AppSettings) =>
    update({ ...settings, [key]: !settings[key] });
  const setTheme = (theme: AppSettings["theme"]) =>
    update({ ...settings, theme });
  const setInterval = (normalIntervalMs: number) =>
    update({
      ...settings,
      normalIntervalMs,
      fastIntervalMs: Math.min(settings.fastIntervalMs, normalIntervalMs),
    });
  return (
    <article className="panel">
      <header>
        <h2>
          <SlidersHorizontal size={17} />
          Settings
        </h2>
        <span className="panel-copy">Stored only on this device</span>
      </header>
      <div className="settings-list">
        <label>
          <span>
            <b>Theme</b>
            <small>Choose the desktop appearance.</small>
          </span>
          <select
            aria-label="Theme"
            value={settings.theme}
            onChange={(event) =>
              void setTheme(event.target.value as AppSettings["theme"])
            }
          >
            <option value="dark">Dark</option>
            <option value="light">Light</option>
            <option value="system">System</option>
          </select>
        </label>
        <label>
          <span>
            <b>Inventory refresh</b>
            <small>How often normal system inventory is collected.</small>
          </span>
          <select
            aria-label="Inventory refresh interval"
            value={settings.normalIntervalMs}
            onChange={(event) => void setInterval(Number(event.target.value))}
          >
            <option value="3000">Every 3 seconds</option>
            <option value="10000">Every 10 seconds</option>
            <option value="30000">Every 30 seconds</option>
          </select>
        </label>
        {(
          [
            [
              "privacyMode",
              "Privacy mode",
              "Hide sensitive information in the interface where supported.",
            ],
            [
              "redactOnExport",
              "Redact reports",
              "Remove hostnames, paths, addresses, and serials from exports.",
            ],
            [
              "notificationsEnabled",
              "Local notifications",
              "Receive alerts for notable health changes.",
            ],
            [
              "paused",
              "Pause monitoring",
              "Stop new metric collection until resumed.",
            ],
            [
              "allowProcessControl",
              "Allow process control",
              "Enable explicitly confirmed process actions.",
            ],
            [
              "minimizeToTray",
              "Minimize to tray",
              "Keep SystemAtlas running when its window closes.",
            ],
          ] as Array<[keyof AppSettings, string, string]>
        ).map(([key, label, description]) => (
          <label key={key}>
            <span>
              <b>{label}</b>
              <small>{description}</small>
            </span>
            <input
              type="checkbox"
              checked={Boolean(settings[key])}
              onChange={() => void toggle(key)}
            />
          </label>
        ))}
      </div>
    </article>
  );
}

export default function App() {
  const [page, setPage] = useState<Page>("Overview");
  const [overview, setOverview] = useState<Overview | null>(null);
  const [snapshot, setSnapshot] = useState<SystemSnapshot | null>(null);
  const [settings, setSettings] = useState<AppSettings | null>(null);
  const [history, setHistory] = useState<HistoryPoint[]>([]);
  const [range, setRange] = useState<"hours24" | "days7" | "days30" | "days90">(
    "hours24",
  );
  const [error, setError] = useState<string | null>(null);
  const [refreshing, setRefreshing] = useState(false);
  const load = useCallback(async () => {
    try {
      const [nextOverview, nextSnapshot, nextSettings] = await Promise.all([
        getOverview(),
        getSnapshot(),
        getSettings(),
      ]);
      setOverview(nextOverview);
      setSnapshot(nextSnapshot);
      setSettings(nextSettings);
      setError(null);
    } catch (reason) {
      setError(
        reason instanceof Error
          ? reason.message
          : "Unable to connect to SystemAtlas.",
      );
    }
  }, []);
  useEffect(() => {
    void load();
    let unlisten: (() => void) | undefined;
    void subscribeOverview((next) => setOverview(next)).then((stop) => {
      unlisten = stop;
    });
    return () => unlisten?.();
  }, [load]);
  useEffect(() => {
    let unlisten: (() => void) | undefined;
    void subscribeNavigation((destination) => {
      if (destination === "diagnostics") setPage("Diagnostics");
    }).then((stop) => {
      unlisten = stop;
    });
    return () => unlisten?.();
  }, []);
  useEffect(() => {
    if (!settings) return;
    const light =
      settings.theme === "light" ||
      (settings.theme === "system" &&
        window.matchMedia("(prefers-color-scheme: light)").matches);
    document.documentElement.dataset.theme = light ? "light" : "dark";
  }, [settings]);
  useEffect(() => {
    if (page === "History")
      void getHistory(range)
        .then(setHistory)
        .catch((reason) =>
          setError(
            reason instanceof Error
              ? reason.message
              : "Unable to load history.",
          ),
        );
  }, [page, range]);
  const manualRefresh = async () => {
    setRefreshing(true);
    try {
      await refreshSnapshot();
      await load();
    } finally {
      setRefreshing(false);
    }
  };
  const updateSettings = async (next: AppSettings) => {
    const saved = await saveSettings(next);
    setSettings(saved);
  };
  const runProcessAction = async (
    pid: number,
    action: "terminate" | "kill",
  ) => {
    const verb = action === "kill" ? "kill" : "terminate";
    if (
      !window.confirm(
        `Are you sure you want to ${verb} process ${pid}? Unsaved work in that process may be lost.`,
      )
    )
      return;
    try {
      await controlProcess(pid, action);
      await manualRefresh();
    } catch (reason) {
      setError(
        reason instanceof Error
          ? reason.message
          : `Could not ${verb} process ${pid}.`,
      );
    }
  };
  if (!overview || !snapshot || !settings)
    return (
      <main className="loading-shell">
        <section className="loading-card">
          <Gauge className={error ? "" : "spin"} size={32} />
          <h1>SystemAtlas</h1>
          <p>{error ?? "Reading local system telemetry…"}</p>
          {error && (
            <button className="button secondary" onClick={() => void load()}>
              Try again
            </button>
          )}
        </section>
      </main>
    );
  const body =
    page === "Overview" ? (
      <OverviewPage overview={overview} setPage={setPage} />
    ) : page === "Diagnostics" ? (
      <DiagnosticsPage overview={overview} />
    ) : page === "History" ? (
      <HistoryPage history={history} range={range} setRange={setRange} />
    ) : page === "Reports" ? (
      <ReportsPage settings={settings} />
    ) : page === "Settings" ? (
      <SettingsPage settings={settings} update={updateSettings} />
    ) : (
      <ResourcePage
        page={page}
        snapshot={snapshot}
        processControlEnabled={settings.allowProcessControl}
        onProcessAction={(pid, action) => void runProcessAction(pid, action)}
      />
    );
  return (
    <div className="app-shell">
      {!settings.firstRunComplete && (
        <div
          className="welcome-backdrop"
          role="dialog"
          aria-modal="true"
          aria-labelledby="welcome-title"
        >
          <section className="welcome-card">
            <ShieldCheck size={27} />
            <p className="eyebrow">WELCOME TO SYSTEMATLAS</p>
            <h2 id="welcome-title">Know your machine.</h2>
            <p>
              SystemAtlas reads system information locally. It does not require
              an account, send telemetry, or upload your inventory. You control
              monitoring, history, and report redaction in Settings.
            </p>
            <button
              className="button primary"
              onClick={() =>
                void updateSettings({ ...settings, firstRunComplete: true })
              }
            >
              Start monitoring
            </button>
          </section>
        </div>
      )}
      <aside className="sidebar">
        <div className="brand">
          <span className="brand-mark">
            <Gauge size={19} />
          </span>
          <span>
            system<span>atlas</span>
          </span>
        </div>
        <nav aria-label="Primary navigation">
          {nav.map(([label, Icon]) => (
            <button
              key={label}
              className={`nav-item ${page === label ? "active" : ""}`}
              aria-current={page === label ? "page" : undefined}
              onClick={() => setPage(label)}
              title={label}
            >
              <Icon size={17} />
              {label}
            </button>
          ))}
        </nav>
        <div className="sidebar-foot">
          <span className="live-dot" />
          Monitoring{" "}
          <span className="online">
            {settings.paused ? "PAUSED" : "ONLINE"}
          </span>
        </div>
      </aside>
      <main className="content">
        <header className="topbar">
          <div>
            <p className="eyebrow">{overview.system.hostname}</p>
            <h1>{page}</h1>
          </div>
          <div className="top-actions">
            <span className="uptime">
              Uptime {uptime(overview.system.uptimeSeconds)}
            </span>
            <button
              className="button secondary"
              disabled={refreshing}
              onClick={() => void manualRefresh()}
            >
              <RefreshCw className={refreshing ? "spin" : ""} size={15} />
              {refreshing ? "Refreshing" : "Refresh"}
            </button>
          </div>
        </header>
        {error && (
          <div className="notice">
            <AlertTriangle size={16} />
            {error}
          </div>
        )}
        {body}
      </main>
    </div>
  );
}
