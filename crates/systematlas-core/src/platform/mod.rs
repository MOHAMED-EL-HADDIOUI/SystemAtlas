//! Platform-specific helpers. Each OS implements the strongest supported
//! behavior; missing capabilities return structured unavailability.

#[cfg(target_os = "linux")]
pub mod linux;
#[cfg(target_os = "macos")]
pub mod macos;
#[cfg(target_os = "windows")]
pub mod windows;

pub fn os_family() -> &'static str {
    std::env::consts::OS
}

pub fn desktop_environment() -> Option<String> {
    #[cfg(not(target_os = "linux"))]
    {
        return None;
    }
    #[cfg(target_os = "linux")]
    {
        std::env::var("XDG_CURRENT_DESKTOP")
            .ok()
            .or_else(|| std::env::var("DESKTOP_SESSION").ok())
            .filter(|s| !s.is_empty())
    }
}

pub fn os_release_field(key: &str) -> Option<String> {
    #[cfg(not(target_os = "linux"))]
    {
        let _ = key;
        return None;
    }
    #[cfg(target_os = "linux")]
    {
        let text = std::fs::read_to_string("/etc/os-release").ok()?;
        for line in text.lines() {
            let line = line.trim();
            if let Some(rest) = line.strip_prefix(&format!("{key}=")) {
                return Some(rest.trim_matches('"').to_string());
            }
        }
        None
    }
}

pub fn distribution_name() -> Option<String> {
    os_release_field("PRETTY_NAME").or_else(|| os_release_field("NAME"))
}

pub fn default_route() -> Option<String> {
    #[cfg(target_os = "linux")]
    {
        return linux::default_route();
    }
    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

pub fn dns_servers() -> Option<Vec<String>> {
    #[cfg(not(target_os = "linux"))]
    {
        return None;
    }
    #[cfg(target_os = "linux")]
    {
        let text = std::fs::read_to_string("/etc/resolv.conf").ok()?;
        let servers: Vec<String> = text
            .lines()
            .filter_map(|line| {
                let line = line.trim();
                line.strip_prefix("nameserver ")
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
            })
            .collect();
        if servers.is_empty() {
            None
        } else {
            Some(servers)
        }
    }
}
