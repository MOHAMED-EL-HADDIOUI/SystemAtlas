use crate::models::*;
use crate::privacy::redact_snapshot;
use crate::utils::format_bytes;

pub fn export_report(
    snapshot: SystemSnapshotV1,
    diagnostics: &DiagnosticReportV1,
    health: &HealthScoreV1,
    request: &ExportRequestV1,
) -> ExportResultV1 {
    let redacted = request.redact;
    let snapshot = if redacted {
        redact_snapshot(snapshot)
    } else {
        snapshot
    };
    let (filename, content) = match request.format {
        ReportFormat::Json => (
            "systematlas-report.json".into(),
            json_report(&snapshot, diagnostics, health),
        ),
        ReportFormat::Markdown => (
            "systematlas-report.md".into(),
            markdown_report(&snapshot, diagnostics, health),
        ),
        ReportFormat::Csv => (
            "systematlas-report.csv".into(),
            csv_report(&snapshot, diagnostics, health),
        ),
    };
    ExportResultV1 {
        format: request.format.clone(),
        filename,
        content,
        redacted,
    }
}

fn json_report(
    snapshot: &SystemSnapshotV1,
    diagnostics: &DiagnosticReportV1,
    health: &HealthScoreV1,
) -> String {
    serde_json::json!({
        "schemaVersion": SCHEMA_VERSION,
        "generatedAt": snapshot.collected_at,
        "health": health,
        "diagnostics": diagnostics,
        "snapshot": snapshot,
    })
    .to_string()
}

fn markdown_report(
    snapshot: &SystemSnapshotV1,
    diagnostics: &DiagnosticReportV1,
    health: &HealthScoreV1,
) -> String {
    let mut md = String::new();
    md.push_str("# SystemAtlas report\n\n");
    md.push_str(&format!(
        "**Host:** {}  \n**OS:** {} {}  \n**Uptime:** {}s  \n**Health:** {}/100 — {}\n\n",
        snapshot.system.hostname,
        snapshot.system.os_name,
        snapshot.system.os_version,
        snapshot.system.uptime_seconds,
        health.overall,
        health.summary
    ));
    md.push_str("## Hardware\n\n");
    md.push_str(&format!(
        "- CPU: {} ({:.0}% used)\n- Memory: {} / {} ({:.0}%)\n- GPU devices: {}\n- Volumes: {}\n\n",
        snapshot.cpu.brand,
        snapshot.cpu.global_usage_percent,
        format_bytes(snapshot.memory.used_bytes),
        format_bytes(snapshot.memory.total_bytes),
        snapshot.memory.usage_percent,
        snapshot.gpu.devices.len(),
        snapshot.disks.volumes.len()
    ));
    md.push_str("## Health categories\n\n");
    for cat in &health.categories {
        md.push_str(&format!("- {} — {}/100\n", cat.name, cat.score));
    }
    md.push_str("\n## Diagnostics\n\n");
    if diagnostics.results.is_empty() {
        md.push_str("No issues detected.\n\n");
    } else {
        for item in &diagnostics.results {
            md.push_str(&format!(
                "### {} ({:?})\n\n{}\n\nEvidence: {}\n\nRecommendation: {}\n\n",
                item.title, item.severity, item.description, item.evidence, item.recommendation
            ));
        }
    }
    md.push_str("## Listening ports\n\n");
    for sock in snapshot
        .ports
        .sockets
        .iter()
        .filter(|s| s.listening)
        .take(40)
    {
        md.push_str(&format!(
            "- {} {}:{} ({})\n",
            format!("{:?}", sock.protocol).to_uppercase(),
            sock.local_address,
            sock.local_port,
            sock.process.value.clone().unwrap_or_else(|| "-".into())
        ));
    }
    md.push('\n');
    md
}

fn csv_report(
    snapshot: &SystemSnapshotV1,
    diagnostics: &DiagnosticReportV1,
    health: &HealthScoreV1,
) -> String {
    let mut csv = String::from("section,key,value\n");
    csv.push_str(&format!(
        "summary,hostname,{}\n",
        csv_escape(&snapshot.system.hostname)
    ));
    csv.push_str(&format!(
        "summary,os,{}\n",
        csv_escape(&snapshot.system.os_name)
    ));
    csv.push_str(&format!("summary,health,{}\n", health.overall));
    csv.push_str(&format!(
        "cpu,usage,{:.1}\n",
        snapshot.cpu.global_usage_percent
    ));
    csv.push_str(&format!(
        "memory,usage,{:.1}\n",
        snapshot.memory.usage_percent
    ));
    for item in &diagnostics.results {
        csv.push_str(&format!(
            "diagnostic,{},{}\n",
            csv_escape(&item.id),
            csv_escape(&item.title)
        ));
    }
    csv
}

fn csv_escape(value: &str) -> String {
    if value.contains(',') || value.contains('"') || value.contains('\n') {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostics::{analyze, health_score};
    use crate::fixtures::linux_workstation_fixture;

    #[test]
    fn markdown_export_contains_title() {
        let snap = linux_workstation_fixture();
        let diag = analyze(&snap);
        let health = health_score(&snap, &diag);
        let report = export_report(
            snap,
            &diag,
            &health,
            &ExportRequestV1 {
                format: ReportFormat::Markdown,
                redact: true,
            },
        );
        assert!(report.content.contains("# SystemAtlas report"));
        assert!(report.redacted);
        assert_eq!(report.filename, "systematlas-report.md");
    }
}
