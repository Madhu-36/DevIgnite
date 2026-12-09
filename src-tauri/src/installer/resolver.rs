use crate::error::{AppError, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoteVersion {
    pub tool_name: String,
    pub version: String,
    pub lts: Option<String>,
    pub release_date: Option<String>,
    pub download_url: String,
}

pub fn get_node_catalog() -> Vec<RemoteVersion> {
    vec![
        RemoteVersion {
            tool_name: "node".into(),
            version: "20.11.0".into(),
            lts: Some("Iron".into()),
            release_date: Some("2024-01-09".into()),
            download_url: "https://nodejs.org/dist/v20.11.0/node-v20.11.0-win-x64.zip".into(),
        },
        RemoteVersion {
            tool_name: "node".into(),
            version: "20.10.0".into(),
            lts: Some("Iron".into()),
            release_date: Some("2023-11-21".into()),
            download_url: "https://nodejs.org/dist/v20.10.0/node-v20.10.0-win-x64.zip".into(),
        },
        RemoteVersion {
            tool_name: "node".into(),
            version: "18.19.0".into(),
            lts: Some("Hydrogen".into()),
            release_date: Some("2023-11-29".into()),
            download_url: "https://nodejs.org/dist/v18.19.0/node-v18.19.0-win-x64.zip".into(),
        },
        RemoteVersion {
            tool_name: "node".into(),
            version: "18.18.2".into(),
            lts: Some("Hydrogen".into()),
            release_date: Some("2023-10-13".into()),
            download_url: "https://nodejs.org/dist/v18.18.2/node-v18.18.2-win-x64.zip".into(),
        },
        RemoteVersion {
            tool_name: "node".into(),
            version: "21.6.2".into(),
            lts: None,
            release_date: Some("2024-02-06".into()),
            download_url: "https://nodejs.org/dist/v21.6.2/node-v21.6.2-win-x64.zip".into(),
        },
    ]
}

pub fn get_python_catalog() -> Vec<RemoteVersion> {
    vec![
        RemoteVersion {
            tool_name: "python".into(),
            version: "3.12.1".into(),
            lts: Some("Stable".into()),
            release_date: Some("2023-12-08".into()),
            download_url: "https://github.com/indygreg/python-build-standalone/releases/download/20240224/cpython-3.12.1+20240224-x86_64-pc-windows-msvc-shared-install_only.tar.gz".into(),
        },
        RemoteVersion {
            tool_name: "python".into(),
            version: "3.11.8".into(),
            lts: Some("Security".into()),
            release_date: Some("2024-02-06".into()),
            download_url: "https://github.com/indygreg/python-build-standalone/releases/download/20240224/cpython-3.11.8+20240224-x86_64-pc-windows-msvc-shared-install_only.tar.gz".into(),
        },
        RemoteVersion {
            tool_name: "python".into(),
            version: "3.10.13".into(),
            lts: Some("Security".into()),
            release_date: Some("2023-08-25".into()),
            download_url: "https://github.com/indygreg/python-build-standalone/releases/download/20240224/cpython-3.10.13+20240224-x86_64-pc-windows-msvc-shared-install_only.tar.gz".into(),
        },
    ]
}

pub fn get_go_catalog() -> Vec<RemoteVersion> {
    vec![
        RemoteVersion {
            tool_name: "go".into(),
            version: "1.22.0".into(),
            lts: Some("Current".into()),
            release_date: Some("2024-02-06".into()),
            download_url: "https://golang.org/dl/go1.22.0.windows-amd64.zip".into(),
        },
        RemoteVersion {
            tool_name: "go".into(),
            version: "1.21.6".into(),
            lts: Some("Stable".into()),
            release_date: Some("2024-01-09".into()),
            download_url: "https://golang.org/dl/go1.21.6.windows-amd64.zip".into(),
        },
        RemoteVersion {
            tool_name: "go".into(),
            version: "1.20.13".into(),
            lts: Some("Maintenance".into()),
            release_date: Some("2024-01-09".into()),
            download_url: "https://golang.org/dl/go1.20.13.windows-amd64.zip".into(),
        },
    ]
}

pub fn get_rust_catalog() -> Vec<RemoteVersion> {
    vec![
        RemoteVersion {
            tool_name: "rust".into(),
            version: "1.76.0".into(),
            lts: Some("Stable".into()),
            release_date: Some("2024-02-08".into()),
            download_url:
                "https://static.rust-lang.org/dist/rust-1.76.0-x86_64-pc-windows-msvc.tar.gz".into(),
        },
        RemoteVersion {
            tool_name: "rust".into(),
            version: "1.75.0".into(),
            lts: Some("Stable".into()),
            release_date: Some("2023-12-28".into()),
            download_url:
                "https://static.rust-lang.org/dist/rust-1.75.0-x86_64-pc-windows-msvc.tar.gz".into(),
        },
    ]
}

pub fn get_catalog_for_tool(tool: &str) -> Vec<RemoteVersion> {
    match tool.to_lowercase().as_str() {
        "node" => get_node_catalog(),
        "python" => get_python_catalog(),
        "go" => get_go_catalog(),
        "rust" => get_rust_catalog(),
        _ => {
            let mut all = get_node_catalog();
            all.extend(get_python_catalog());
            all.extend(get_go_catalog());
            all.extend(get_rust_catalog());
            all
        }
    }
}

pub fn resolve_download_url(tool: &str, version: &str, os: &str, arch: &str) -> Result<String> {
    let norm_tool = tool.trim().to_lowercase();
    let ver = version.trim().trim_start_matches('v');

    match norm_tool.as_str() {
        "node" => {
            let (platform, ext) = match (os, arch) {
                ("windows", "aarch64") => ("win-arm64", "zip"),
                ("windows", _) => ("win-x64", "zip"),
                ("macos", "aarch64") => ("darwin-arm64", "tar.gz"),
                ("macos", _) => ("darwin-x64", "tar.gz"),
                ("linux", "aarch64") => ("linux-arm64", "tar.gz"),
                ("linux", _) => ("linux-x64", "tar.gz"),
                _ => {
                    return Err(AppError::Installation(format!(
                        "Unsupported OS/arch for Node.js: {}/{}",
                        os, arch
                    )))
                }
            };
            Ok(format!(
                "https://nodejs.org/dist/v{0}/node-v{0}-{1}.{2}",
                ver, platform, ext
            ))
        }
        "go" => {
            let (platform, ext) = match (os, arch) {
                ("windows", "aarch64") => ("windows-arm64", "zip"),
                ("windows", _) => ("windows-amd64", "zip"),
                ("macos", "aarch64") => ("darwin-arm64", "tar.gz"),
                ("macos", _) => ("darwin-amd64", "tar.gz"),
                ("linux", "aarch64") => ("linux-arm64", "tar.gz"),
                ("linux", _) => ("linux-amd64", "tar.gz"),
                _ => {
                    return Err(AppError::Installation(format!(
                        "Unsupported OS/arch for Go: {}/{}",
                        os, arch
                    )))
                }
            };
            Ok(format!(
                "https://golang.org/dl/go{0}.{1}.{2}",
                ver, platform, ext
            ))
        }
        "python" => {
            let target = match (os, arch) {
                ("windows", _) => "x86_64-pc-windows-msvc-shared-install_only",
                ("macos", "aarch64") => "aarch64-apple-darwin-install_only",
                ("macos", _) => "x86_64-apple-darwin-install_only",
                ("linux", "aarch64") => "aarch64-unknown-linux-gnu-install_only",
                ("linux", _) => "x86_64-unknown-linux-gnu-install_only",
                _ => {
                    return Err(AppError::Installation(format!(
                        "Unsupported OS/arch for Python: {}/{}",
                        os, arch
                    )))
                }
            };
            Ok(format!(
                "https://github.com/indygreg/python-build-standalone/releases/download/20240224/cpython-{0}+20240224-{1}.tar.gz",
                ver, target
            ))
        }
        "rust" => {
            let triple = match (os, arch) {
                ("windows", "aarch64") => "aarch64-pc-windows-msvc",
                ("windows", _) => "x86_64-pc-windows-msvc",
                ("macos", "aarch64") => "aarch64-apple-darwin",
                ("macos", _) => "x86_64-apple-darwin",
                ("linux", "aarch64") => "aarch64-unknown-linux-gnu",
                ("linux", _) => "x86_64-unknown-linux-gnu",
                _ => {
                    return Err(AppError::Installation(format!(
                        "Unsupported OS/arch for Rust: {}/{}",
                        os, arch
                    )))
                }
            };
            Ok(format!(
                "https://static.rust-lang.org/dist/rust-{0}-{1}.tar.gz",
                ver, triple
            ))
        }
        _ => Err(AppError::Installation(format!(
            "Unsupported runtime: {}",
            tool
        ))),
    }
}

pub fn search_catalog(tool: Option<&str>, query: &str, lts_only: bool) -> Vec<RemoteVersion> {
    let base = get_catalog_for_tool(tool.unwrap_or("all"));
    let q = query.trim().to_lowercase();

    base.into_iter()
        .filter(|entry| !lts_only || entry.lts.is_some())
        .filter(|entry| {
            q.is_empty()
                || entry.version.to_lowercase().contains(&q)
                || entry.tool_name.to_lowercase().contains(&q)
                || entry
                    .lts
                    .as_deref()
                    .is_some_and(|l| l.to_lowercase().contains(&q))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resolve_download_url_cross_platform() {
        let win_node = resolve_download_url("node", "20.11.0", "windows", "x86_64").unwrap();
        assert_eq!(
            win_node,
            "https://nodejs.org/dist/v20.11.0/node-v20.11.0-win-x64.zip"
        );

        let mac_arm_node = resolve_download_url("node", "v20.11.0", "macos", "aarch64").unwrap();
        assert_eq!(
            mac_arm_node,
            "https://nodejs.org/dist/v20.11.0/node-v20.11.0-darwin-arm64.tar.gz"
        );

        let linux_go = resolve_download_url("go", "1.22.0", "linux", "x86_64").unwrap();
        assert_eq!(
            linux_go,
            "https://golang.org/dl/go1.22.0.linux-amd64.tar.gz"
        );

        assert!(resolve_download_url("ruby", "3.3.0", "linux", "x86_64").is_err());
    }

    #[test]
    fn test_search_catalog_filters_lts_and_query() {
        let all_lts = search_catalog(Some("node"), "", true);
        assert!(all_lts.iter().all(|v| v.lts.is_some()));
        assert!(!all_lts.iter().any(|v| v.version == "21.6.2"));

        let match_iron = search_catalog(Some("node"), "iron", true);
        assert_eq!(match_iron.len(), 2);
    }
}
