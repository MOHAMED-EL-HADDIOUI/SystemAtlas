use std::path::{Path, PathBuf};

use rusqlite::{params, Connection, OptionalExtension};

use crate::errors::{AppError, AppResult};
use crate::models::*;

pub struct Store {
    conn: Connection,
    path: PathBuf,
}

impl Store {
    pub fn open(path: impl AsRef<Path>) -> AppResult<Self> {
        if let Some(parent) = path.as_ref().parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(&path)?;
        conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;
            CREATE TABLE IF NOT EXISTS history_raw (
                ts INTEGER PRIMARY KEY,
                cpu REAL NOT NULL,
                memory REAL NOT NULL,
                swap REAL NOT NULL,
                gpu REAL,
                disk REAL,
                net_rx REAL NOT NULL,
                net_tx REAL NOT NULL
            );
            CREATE TABLE IF NOT EXISTS events (
                id TEXT PRIMARY KEY,
                ts INTEGER NOT NULL,
                kind TEXT NOT NULL,
                title TEXT NOT NULL,
                detail TEXT NOT NULL,
                severity TEXT NOT NULL,
                category TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS settings (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                json TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_events_ts ON events(ts);
            ",
        )?;
        Ok(Self {
            conn,
            path: path.as_ref().to_path_buf(),
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn database_bytes(&self) -> AppResult<u64> {
        Ok(std::fs::metadata(&self.path)?.len())
    }

    pub fn load_settings(&self) -> AppResult<AppSettingsV1> {
        let json: Option<String> = self
            .conn
            .query_row("SELECT json FROM settings WHERE id = 1", [], |row| {
                row.get(0)
            })
            .optional()?;
        match json {
            Some(json) => Ok(serde_json::from_str(&json)?),
            None => Ok(AppSettingsV1::default()),
        }
    }

    pub fn save_settings(&self, settings: &AppSettingsV1) -> AppResult<()> {
        let json = serde_json::to_string(settings)?;
        self.conn.execute(
            "INSERT INTO settings (id, json) VALUES (1, ?1)
             ON CONFLICT(id) DO UPDATE SET json = excluded.json",
            params![json],
        )?;
        Ok(())
    }

    pub fn insert_history(&self, point: &HistoryPointV1) -> AppResult<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO history_raw (ts, cpu, memory, swap, gpu, disk, net_rx, net_tx)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                point.ts,
                point.cpu_percent,
                point.memory_percent,
                point.swap_percent,
                point.gpu_percent,
                point.disk_percent,
                point.net_rx_bps,
                point.net_tx_bps,
            ],
        )?;
        Ok(())
    }

    pub fn query_history(&self, range: HistoryRange) -> AppResult<Vec<HistoryPointV1>> {
        let since = now_millis() - range.duration_millis();
        let mut stmt = self.conn.prepare(
            "SELECT ts, cpu, memory, swap, gpu, disk, net_rx, net_tx
             FROM history_raw WHERE ts >= ?1 ORDER BY ts ASC",
        )?;
        let rows = stmt.query_map(params![since], |row| {
            Ok(HistoryPointV1 {
                ts: row.get(0)?,
                cpu_percent: row.get(1)?,
                memory_percent: row.get(2)?,
                swap_percent: row.get(3)?,
                gpu_percent: row.get(4)?,
                disk_percent: row.get(5)?,
                net_rx_bps: row.get(6)?,
                net_tx_bps: row.get(7)?,
            })
        })?;
        let mut points = Vec::new();
        for row in rows {
            points.push(row?);
        }
        Ok(points)
    }

    pub fn insert_event(&self, event: &SystemEventV1) -> AppResult<()> {
        let kind = serde_json::to_string(&event.kind)?;
        let severity = serde_json::to_string(&event.severity)?;
        self.conn.execute(
            "INSERT OR REPLACE INTO events (id, ts, kind, title, detail, severity, category)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                event.id,
                event.collected_at,
                kind,
                event.title,
                event.detail,
                severity,
                event.category
            ],
        )?;
        Ok(())
    }

    pub fn recent_events(&self, limit: usize) -> AppResult<Vec<SystemEventV1>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, ts, kind, title, detail, severity, category
             FROM events ORDER BY ts DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit as i64], |row| {
            let kind: String = row.get(2)?;
            let severity: String = row.get(5)?;
            Ok(SystemEventV1 {
                id: row.get(0)?,
                collected_at: row.get(1)?,
                kind: serde_json::from_str(&kind).unwrap_or(SystemEventKind::ResourceAnomaly),
                title: row.get(3)?,
                detail: row.get(4)?,
                severity: serde_json::from_str(&severity).unwrap_or(Severity::Info),
                category: row.get(6)?,
            })
        })?;
        let mut events = Vec::new();
        for row in rows {
            events.push(row?);
        }
        Ok(events)
    }

    pub fn prune(&self, settings: &RetentionSettingsV1) -> AppResult<()> {
        let raw_cut = now_millis() - (settings.raw_seconds as i64 * 1000);
        self.conn
            .execute("DELETE FROM history_raw WHERE ts < ?1", params![raw_cut])?;
        let event_cut = now_millis() - (settings.long_seconds as i64 * 1000);
        self.conn
            .execute("DELETE FROM events WHERE ts < ?1", params![event_cut])?;
        Ok(())
    }
}

pub fn default_db_path() -> AppResult<PathBuf> {
    let base = dirs::data_dir().ok_or_else(|| AppError::message("No data directory"))?;
    Ok(base.join("systematlas").join("metrics.db"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_history_and_settings() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path().join("t.db")).unwrap();
        let mut settings = AppSettingsV1::default();
        settings.privacy_mode = true;
        store.save_settings(&settings).unwrap();
        assert!(store.load_settings().unwrap().privacy_mode);

        store
            .insert_history(&HistoryPointV1 {
                ts: now_millis(),
                cpu_percent: 12.0,
                memory_percent: 40.0,
                swap_percent: 0.0,
                gpu_percent: None,
                disk_percent: Some(50.0),
                net_rx_bps: 100.0,
                net_tx_bps: 50.0,
            })
            .unwrap();
        let points = store.query_history(HistoryRange::Hours24).unwrap();
        assert_eq!(points.len(), 1);
        assert_eq!(points[0].cpu_percent, 12.0);
    }
}
