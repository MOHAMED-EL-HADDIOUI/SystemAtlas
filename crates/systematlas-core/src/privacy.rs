use crate::models::*;

/// Redact fields that can identify a person or machine before sharing a report.
pub fn redact_snapshot(mut snapshot: SystemSnapshotV1) -> SystemSnapshotV1 {
    snapshot.system.hostname = "[redacted]".into();
    snapshot.system.motherboard.serial = Availability::none("Redacted");
    snapshot.system.product.serial = Availability::none("Redacted");
    snapshot.system.bios.date = snapshot.system.bios.date.clone();

    for iface in &mut snapshot.network.interfaces {
        iface.mac = Availability::none("Redacted");
        iface.ipv4 = iface.ipv4.iter().map(|_| "[redacted]".into()).collect();
        iface.ipv6 = iface.ipv6.iter().map(|_| "[redacted]".into()).collect();
    }
    snapshot.network.dns_servers = match snapshot.network.dns_servers.value.take() {
        Some(list) => Availability::some(list.into_iter().map(|_| "[redacted]".into()).collect()),
        None => Availability::none("Redacted"),
    };

    for proc in &mut snapshot.processes.processes {
        proc.user = Availability::none("Redacted");
        proc.exe_path = Availability::none("Redacted");
        proc.command = Availability::none("Redacted");
    }

    for sock in &mut snapshot.ports.sockets {
        sock.local_address = redact_ip(&sock.local_address);
        sock.remote_address = redact_ip(&sock.remote_address);
        sock.executable = Availability::none("Redacted");
    }

    for tool in &mut snapshot.software.tools {
        if let Some(path) = tool.path.value.as_mut() {
            *path = redact_home(path);
        }
    }
    snapshot
}

pub fn redact_text(input: &str) -> String {
    let mut out = input.to_string();
    if let Ok(home) = std::env::var("HOME") {
        if !home.is_empty() {
            out = out.replace(&home, "~");
        }
    }
    if let Ok(user) = std::env::var("USER") {
        if user.len() > 1 {
            out = out.replace(&user, "[user]");
        }
    }
    out
}

fn redact_ip(ip: &str) -> String {
    if ip == "127.0.0.1" || ip == "::1" || ip == "0.0.0.0" || ip == "*" || ip == "::" {
        ip.into()
    } else {
        "[redacted]".into()
    }
}

fn redact_home(path: &str) -> String {
    if let Ok(home) = std::env::var("HOME") {
        if path.starts_with(&home) {
            return path.replacen(&home, "~", 1);
        }
    }
    path.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::linux_workstation_fixture;

    #[test]
    fn redacts_hostname_and_mac() {
        let snap = redact_snapshot(linux_workstation_fixture());
        assert_eq!(snap.system.hostname, "[redacted]");
        assert!(snap.network.interfaces.iter().all(|i| !i.mac.available));
    }
}
