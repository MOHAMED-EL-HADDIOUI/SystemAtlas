use crate::models::*;
use crate::providers::PlatformPortProvider;

pub struct OsPortProvider;

impl PlatformPortProvider for OsPortProvider {
    fn collect(&self) -> PortSnapshotV1 {
        #[cfg(target_os = "linux")]
        {
            let sockets = crate::platform::linux::parse_proc_net_sockets();
            return finalize(sockets);
        }
        #[cfg(not(target_os = "linux"))]
        {
            PortSnapshotV1 {
                schema_version: SCHEMA_VERSION,
                collected_at: now_millis(),
                sockets: vec![],
                listening_count: 0,
                established_count: 0,
                capability: CapabilityStatus::unsupported(
                    "ports",
                    "Ports",
                    "Local socket inspection is implemented for Linux in v1; other OS backends follow the same DTO.",
                ),
            }
        }
    }
}

#[cfg(target_os = "linux")]
fn finalize(sockets: Vec<SocketInfoV1>) -> PortSnapshotV1 {
    let listening_count = sockets.iter().filter(|s| s.listening).count();
    let established_count = sockets
        .iter()
        .filter(|s| s.state.eq_ignore_ascii_case("ESTABLISHED"))
        .count();
    PortSnapshotV1 {
        schema_version: SCHEMA_VERSION,
        collected_at: now_millis(),
        sockets,
        listening_count,
        established_count,
        capability: CapabilityStatus::supported("ports", "Ports"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ports_collect_never_panics() {
        let snapshot = OsPortProvider.collect();
        assert_eq!(snapshot.schema_version, SCHEMA_VERSION);
    }
}
