use crate::error::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProjectConfig {
    pub name: Option<String>,
    pub runtimes: HashMap<String, String>,
}

pub fn find_project_config(dir: &Path) -> Option<PathBuf> {
    let candidates = [".devigniterc", ".devigniterc.json", ".devignite.json", ".tool-versions"];
    for name in &candidates {
        let p = dir.join(name);
        if p.exists() {
            return Some(p);
        }
    }
    None
}

pub fn normalize_tool_alias(raw: &str) -> String {
    match raw.trim().to_lowercase().as_str() {
        "nodejs" => "node".to_string(),
        "golang" => "go".to_string(),
        other => other.to_string(),
    }
}

pub fn parse_tool_versions(content: &str) -> ProjectConfig {
    let mut runtimes = HashMap::new();
    for line in content.lines() {
        let stripped = line.split('#').next().unwrap_or("").trim();
        if stripped.is_empty() {
            continue;
        }
        let mut parts = stripped.split_whitespace();
        if let (Some(tool), Some(version)) = (parts.next(), parts.next()) {
            runtimes.insert(
                normalize_tool_alias(tool),
                version.trim_start_matches('v').to_string(),
            );
        }
    }

    ProjectConfig {
        name: Some(".tool-versions".to_string()),
        runtimes,
    }
}

pub fn export_tool_versions(config: &ProjectConfig) -> String {
    let mut entries: Vec<(&String, &String)> = config.runtimes.iter().collect();
    entries.sort_by(|a, b| a.0.cmp(b.0));
    entries
        .into_iter()
        .map(|(tool, ver)| format!("{} {}", tool, ver))
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

pub fn parse_project_config(file_path: &Path) -> Result<ProjectConfig> {
    let content = std::fs::read_to_string(file_path)?;
    if file_path
        .file_name()
        .and_then(|n| n.to_str())
        .map(|n| n == ".tool-versions")
        .unwrap_or(false)
    {
        return Ok(parse_tool_versions(&content));
    }

    let config: ProjectConfig = serde_json::from_str(&content).map_err(|e| {
        crate::error::AppError::ConfigNotFound(format!(
            "Failed to parse {}: {}",
            file_path.display(),
            e
        ))
    })?;
    Ok(config)
}

pub fn generate_sample_config(project_name: &str) -> String {
    let mut runtimes = HashMap::new();
    runtimes.insert("node".to_string(), "20.11.0".to_string());
    runtimes.insert("python".to_string(), "3.12.1".to_string());

    let config = ProjectConfig {
        name: Some(project_name.to_string()),
        runtimes,
    };

    serde_json::to_string_pretty(&config).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_sample_config() {
        let sample = generate_sample_config("test-app");
        assert!(sample.contains("test-app"));
        assert!(sample.contains("node"));
        assert!(sample.contains("20.11.0"));
    }

    #[test]
    fn test_parse_valid_json_config() {
        let json = r#"{
            "name": "frontend-service",
            "runtimes": {
                "node": "18.19.0",
                "python": "3.11.8"
            }
        }"#;
        let config: ProjectConfig = serde_json::from_str(json).unwrap();
        assert_eq!(config.name.unwrap(), "frontend-service");
        assert_eq!(config.runtimes.get("node").unwrap(), "18.19.0");
        assert_eq!(config.runtimes.get("python").unwrap(), "3.11.8");
    }

    #[test]
    fn test_find_project_config_non_existent() {
        let temp = std::env::temp_dir().join("non_existent_project_12345");
        assert!(find_project_config(&temp).is_none());
    }

    #[test]
    fn test_parse_and_export_tool_versions() {
        let content = "# Team toolchain versions\nnodejs v20.11.0\ngolang 1.22.0\npython 3.12.1\n";
        let cfg = parse_tool_versions(content);
        assert_eq!(cfg.runtimes.get("node").unwrap(), "20.11.0");
        assert_eq!(cfg.runtimes.get("go").unwrap(), "1.22.0");
        assert_eq!(cfg.runtimes.get("python").unwrap(), "3.12.1");

        let exported = export_tool_versions(&cfg);
        assert!(exported.contains("go 1.22.0"));
        assert!(exported.contains("node 20.11.0"));
    }
}
