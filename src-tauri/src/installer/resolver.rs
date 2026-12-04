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
