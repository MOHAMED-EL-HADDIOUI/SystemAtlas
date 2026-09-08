//! Linux helpers. Missing sysfs/proc entries return None rather than error.

use std::collections::HashMap;
use std::fs;
use std::net::{Ipv4Addr, Ipv6Addr};
use std::path::Path;

use crate::models::{AddressScope, Availability, SocketInfoV1, SocketProtocol, SystemInfoV1};
use crate::utils::{os_to_string, path_to_string, read_trimmed};

pub fn default_route() -> Option<String> {
    let text = fs::read_to_string("/proc/net/route").ok()?;
    for line in text.lines().skip(1) {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() < 3 {
            continue;
        }
        if cols[1] == "00000000" {
            return Some(cols[0].to_string());
        }
    }
    None
}

pub fn dmi(field: &str) -> Option<String> {
    let value = read_trimmed(format!("/sys/class/dmi/id/{field}"))?;
    if value.eq_ignore_ascii_case("none") || value.eq_ignore_ascii_case("not specified") {
        None
    } else {
        Some(value)
    }
}

pub fn fill_dmi(info: &mut SystemInfoV1) {
    info.motherboard.name =
        Availability::from_option(dmi("board_name"), "DMI board_name unavailable");
    info.motherboard.vendor =
        Availability::from_option(dmi("board_vendor"), "DMI board_vendor unavailable");
    info.motherboard.version =
        Availability::from_option(dmi("board_version"), "DMI board_version unavailable");
    info.motherboard.serial =
        Availability::from_option(dmi("board_serial"), "DMI board_serial unavailable");
    info.bios.vendor = Availability::from_option(dmi("bios_vendor"), "DMI bios_vendor unavailable");
    info.bios.version =
        Availability::from_option(dmi("bios_version"), "DMI bios_version unavailable");
    info.bios.date = Availability::from_option(dmi("bios_date"), "DMI bios_date unavailable");
    info.product.name =
        Availability::from_option(dmi("product_name"), "DMI product_name unavailable");
    info.product.vendor =
        Availability::from_option(dmi("sys_vendor"), "DMI sys_vendor unavailable");
    info.product.version =
        Availability::from_option(dmi("product_version"), "DMI product_version unavailable");
    info.product.serial =
        Availability::from_option(dmi("product_serial"), "DMI product_serial unavailable");
}

pub fn cached_memory_bytes() -> Option<u64> {
    let text = fs::read_to_string("/proc/meminfo").ok()?;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("Cached:") {
            let kb: u64 = rest.split_whitespace().next()?.parse().ok()?;
            return Some(kb * 1024);
        }
    }
    None
}

pub fn cpu_max_freq_mhz() -> Option<u64> {
    let khz = read_trimmed("/sys/devices/system/cpu/cpu0/cpufreq/scaling_max_freq")?;
    khz.parse::<u64>().ok().map(|v| v / 1000)
}

pub fn parse_proc_net_sockets() -> Vec<SocketInfoV1> {
    let mut sockets = Vec::new();
    let inode_to_pid = socket_inode_map();
    for (path, protocol) in [
        ("/proc/net/tcp", SocketProtocol::Tcp),
        ("/proc/net/tcp6", SocketProtocol::Tcp),
        ("/proc/net/udp", SocketProtocol::Udp),
        ("/proc/net/udp6", SocketProtocol::Udp),
    ] {
        if let Ok(text) = fs::read_to_string(path) {
            parse_proc_net_table(
                &text,
                protocol,
                path.contains("6"),
                &inode_to_pid,
                &mut sockets,
            );
        }
    }
    sockets
}

fn parse_proc_net_table(
    text: &str,
    protocol: SocketProtocol,
    ipv6: bool,
    inode_to_pid: &HashMap<u64, u32>,
    out: &mut Vec<SocketInfoV1>,
) {
    for line in text.lines().skip(1) {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() < 10 {
            continue;
        }
        let Some((local_address, local_port)) = parse_hex_endpoint(cols[1], ipv6) else {
            continue;
        };
        let Some((remote_address, remote_port)) = parse_hex_endpoint(cols[2], ipv6) else {
            continue;
        };
        let state = tcp_state(cols[3], protocol);
        let inode: u64 = cols[9].parse().unwrap_or(0);
        let pid = inode_to_pid.get(&inode).copied();
        let listening = protocol == SocketProtocol::Tcp && cols[3] == "0A"
            || protocol == SocketProtocol::Udp && remote_port == 0;
        out.push(SocketInfoV1 {
            protocol,
            local_address: local_address.clone(),
            local_port,
            remote_address,
            remote_port,
            state,
            pid: Availability::from_option(pid, "Process mapping unavailable"),
            process: Availability::none("Process name resolved later"),
            executable: Availability::none("Executable resolved later"),
            scope: address_scope(&local_address),
            listening,
        });
    }
}

fn parse_hex_endpoint(raw: &str, ipv6: bool) -> Option<(String, u16)> {
    let (addr, port) = raw.split_once(':')?;
    let port = u16::from_str_radix(port, 16).ok()?;
    let ip = if ipv6 {
        parse_ipv6_hex(addr)?
    } else {
        parse_ipv4_hex(addr)?
    };
    Some((ip, port))
}

fn parse_ipv4_hex(addr: &str) -> Option<String> {
    let n = u32::from_str_radix(addr, 16).ok()?;
    let bytes = n.to_le_bytes();
    Some(Ipv4Addr::new(bytes[0], bytes[1], bytes[2], bytes[3]).to_string())
}

fn parse_ipv6_hex(addr: &str) -> Option<String> {
    if addr.len() != 32 {
        return None;
    }
    let mut bytes = [0u8; 16];
    // Four 32-bit little-endian words.
    for i in 0..4 {
        let word = u32::from_str_radix(&addr[i * 8..i * 8 + 8], 16).ok()?;
        bytes[i * 4..i * 4 + 4].copy_from_slice(&word.to_le_bytes());
    }
    Some(Ipv6Addr::from(bytes).to_string())
}

fn tcp_state(code: &str, protocol: SocketProtocol) -> String {
    if protocol == SocketProtocol::Udp {
        return "UDP".into();
    }
    match code {
        "01" => "ESTABLISHED",
        "02" => "SYN_SENT",
        "03" => "SYN_RECV",
        "04" => "FIN_WAIT1",
        "05" => "FIN_WAIT2",
        "06" => "TIME_WAIT",
        "07" => "CLOSE",
        "08" => "CLOSE_WAIT",
        "09" => "LAST_ACK",
        "0A" => "LISTEN",
        "0B" => "CLOSING",
        _ => "UNKNOWN",
    }
    .into()
}

pub fn address_scope(ip: &str) -> AddressScope {
    if ip == "0.0.0.0" || ip == "::" || ip == "::0" {
        AddressScope::Unspecified
    } else if ip.starts_with("127.") || ip == "::1" {
        AddressScope::Localhost
    } else if is_private_ip(ip) {
        AddressScope::Lan
    } else if ip.contains('.') || ip.contains(':') {
        AddressScope::Public
    } else {
        AddressScope::Unknown
    }
}

fn is_private_ip(ip: &str) -> bool {
    ip.starts_with("10.")
        || ip.starts_with("192.168.")
        || ip.starts_with("169.254.")
        || ip.starts_with("fc")
        || ip.starts_with("fd")
        || ip.starts_with("fe80:")
        || {
            if let Some(rest) = ip.strip_prefix("172.") {
                rest.split('.')
                    .next()
                    .and_then(|o| o.parse::<u8>().ok())
                    .map(|n| (16..=31).contains(&n))
                    .unwrap_or(false)
            } else {
                false
            }
        }
}

fn socket_inode_map() -> HashMap<u64, u32> {
    let mut map = HashMap::new();
    let Ok(proc) = fs::read_dir("/proc") else {
        return map;
    };
    for entry in proc.flatten() {
        let name = os_to_string(entry.file_name());
        let Ok(pid) = name.parse::<u32>() else {
            continue;
        };
        let fd_dir = entry.path().join("fd");
        let Ok(fds) = fs::read_dir(&fd_dir) else {
            continue;
        };
        for fd in fds.flatten() {
            let Ok(link) = fs::read_link(fd.path()) else {
                continue;
            };
            let s = path_to_string(&link);
            if let Some(inode) = s.strip_prefix("socket:[") {
                if let Some(inode) = inode.strip_suffix(']') {
                    if let Ok(inode) = inode.parse::<u64>() {
                        map.entry(inode).or_insert(pid);
                    }
                }
            }
        }
    }
    map
}

pub fn read_sysfs(path: impl AsRef<Path>) -> Option<String> {
    read_trimmed(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ipv4_endpoint() {
        let (ip, port) = parse_hex_endpoint("0100007F:1F90", false).unwrap();
        assert_eq!(ip, "127.0.0.1");
        assert_eq!(port, 8080);
    }

    #[test]
    fn scopes_localhost() {
        assert_eq!(address_scope("127.0.0.1"), AddressScope::Localhost);
        assert_eq!(address_scope("0.0.0.0"), AddressScope::Unspecified);
        assert_eq!(address_scope("192.168.1.9"), AddressScope::Lan);
    }
}
