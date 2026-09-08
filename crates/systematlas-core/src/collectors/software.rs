use std::time::Duration;

use crate::models::*;
use crate::providers::PlatformSoftwareProvider;
use crate::utils::{first_line, run_command, which_bin};

pub struct PathSoftwareProvider;

struct ToolSpec {
    id: &'static str,
    name: &'static str,
    bin: &'static str,
    args: &'static [&'static str],
    category: SoftwareCategory,
}

const TOOLS: &[ToolSpec] = &[
    ToolSpec {
        id: "node",
        name: "Node.js",
        bin: "node",
        args: &["--version"],
        category: SoftwareCategory::Language,
    },
    ToolSpec {
        id: "npm",
        name: "npm",
        bin: "npm",
        args: &["--version"],
        category: SoftwareCategory::PackageManager,
    },
    ToolSpec {
        id: "pnpm",
        name: "pnpm",
        bin: "pnpm",
        args: &["--version"],
        category: SoftwareCategory::PackageManager,
    },
    ToolSpec {
        id: "yarn",
        name: "Yarn",
        bin: "yarn",
        args: &["--version"],
        category: SoftwareCategory::PackageManager,
    },
    ToolSpec {
        id: "bun",
        name: "Bun",
        bin: "bun",
        args: &["--version"],
        category: SoftwareCategory::Runtime,
    },
    ToolSpec {
        id: "deno",
        name: "Deno",
        bin: "deno",
        args: &["--version"],
        category: SoftwareCategory::Runtime,
    },
    ToolSpec {
        id: "python",
        name: "Python",
        bin: "python3",
        args: &["--version"],
        category: SoftwareCategory::Language,
    },
    ToolSpec {
        id: "pip",
        name: "pip",
        bin: "pip3",
        args: &["--version"],
        category: SoftwareCategory::PackageManager,
    },
    ToolSpec {
        id: "rustc",
        name: "Rust",
        bin: "rustc",
        args: &["--version"],
        category: SoftwareCategory::Language,
    },
    ToolSpec {
        id: "cargo",
        name: "Cargo",
        bin: "cargo",
        args: &["--version"],
        category: SoftwareCategory::PackageManager,
    },
    ToolSpec {
        id: "go",
        name: "Go",
        bin: "go",
        args: &["version"],
        category: SoftwareCategory::Language,
    },
    ToolSpec {
        id: "java",
        name: "Java",
        bin: "java",
        args: &["-version"],
        category: SoftwareCategory::Language,
    },
    ToolSpec {
        id: "dotnet",
        name: ".NET",
        bin: "dotnet",
        args: &["--version"],
        category: SoftwareCategory::Runtime,
    },
    ToolSpec {
        id: "git",
        name: "Git",
        bin: "git",
        args: &["--version"],
        category: SoftwareCategory::Vcs,
    },
    ToolSpec {
        id: "ssh",
        name: "SSH",
        bin: "ssh",
        args: &["-V"],
        category: SoftwareCategory::Vcs,
    },
    ToolSpec {
        id: "docker",
        name: "Docker",
        bin: "docker",
        args: &["--version"],
        category: SoftwareCategory::Container,
    },
    ToolSpec {
        id: "podman",
        name: "Podman",
        bin: "podman",
        args: &["--version"],
        category: SoftwareCategory::Container,
    },
    ToolSpec {
        id: "kubectl",
        name: "kubectl",
        bin: "kubectl",
        args: &["version", "--client", "--short"],
        category: SoftwareCategory::CloudCli,
    },
    ToolSpec {
        id: "psql",
        name: "PostgreSQL",
        bin: "psql",
        args: &["--version"],
        category: SoftwareCategory::Database,
    },
    ToolSpec {
        id: "mysql",
        name: "MySQL",
        bin: "mysql",
        args: &["--version"],
        category: SoftwareCategory::Database,
    },
    ToolSpec {
        id: "redis",
        name: "Redis",
        bin: "redis-cli",
        args: &["--version"],
        category: SoftwareCategory::Database,
    },
    ToolSpec {
        id: "sqlite",
        name: "SQLite",
        bin: "sqlite3",
        args: &["--version"],
        category: SoftwareCategory::Database,
    },
    ToolSpec {
        id: "brew",
        name: "Homebrew",
        bin: "brew",
        args: &["--version"],
        category: SoftwareCategory::PackageManager,
    },
    ToolSpec {
        id: "apt",
        name: "APT",
        bin: "apt",
        args: &["--version"],
        category: SoftwareCategory::PackageManager,
    },
    ToolSpec {
        id: "dnf",
        name: "DNF",
        bin: "dnf",
        args: &["--version"],
        category: SoftwareCategory::PackageManager,
    },
    ToolSpec {
        id: "pacman",
        name: "Pacman",
        bin: "pacman",
        args: &["--version"],
        category: SoftwareCategory::PackageManager,
    },
    ToolSpec {
        id: "snap",
        name: "Snap",
        bin: "snap",
        args: &["--version"],
        category: SoftwareCategory::PackageManager,
    },
    ToolSpec {
        id: "flatpak",
        name: "Flatpak",
        bin: "flatpak",
        args: &["--version"],
        category: SoftwareCategory::PackageManager,
    },
    ToolSpec {
        id: "code",
        name: "VS Code",
        bin: "code",
        args: &["--version"],
        category: SoftwareCategory::Editor,
    },
    ToolSpec {
        id: "chrome",
        name: "Chrome",
        bin: "google-chrome",
        args: &["--version"],
        category: SoftwareCategory::Browser,
    },
    ToolSpec {
        id: "firefox",
        name: "Firefox",
        bin: "firefox",
        args: &["--version"],
        category: SoftwareCategory::Browser,
    },
    ToolSpec {
        id: "aws",
        name: "AWS CLI",
        bin: "aws",
        args: &["--version"],
        category: SoftwareCategory::CloudCli,
    },
];

impl PlatformSoftwareProvider for PathSoftwareProvider {
    fn collect(&self) -> SoftwareSnapshotV1 {
        let mut tools = Vec::new();
        for spec in TOOLS {
            let path = which_bin(spec.bin);
            if let Some(path) = path {
                let version = run_command(spec.bin, spec.args, Duration::from_secs(2))
                    .map(|t| first_line(&t));
                tools.push(SoftwareInfoV1 {
                    id: spec.id.into(),
                    name: spec.name.into(),
                    category: spec.category.clone(),
                    version: Availability::from_option(version, "Version probe failed"),
                    path: Availability::some(path),
                    status: "installed".into(),
                    source: "PATH".into(),
                    notes: Availability::none("No extra notes"),
                });
            } else {
                tools.push(SoftwareInfoV1 {
                    id: spec.id.into(),
                    name: spec.name.into(),
                    category: spec.category.clone(),
                    version: Availability::none("Not found on PATH"),
                    path: Availability::none("Not found on PATH"),
                    status: "missing".into(),
                    source: "PATH".into(),
                    notes: Availability::some(
                        "Best-effort discovery only; not installed automatically.".into(),
                    ),
                });
            }
        }
        SoftwareSnapshotV1 {
            schema_version: SCHEMA_VERSION,
            collected_at: now_millis(),
            tools,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn software_collect_includes_known_bins() {
        let snapshot = PathSoftwareProvider.collect();
        assert!(snapshot
            .tools
            .iter()
            .any(|t| t.id == "git" || t.id == "node" || t.id == "python"));
    }
}
