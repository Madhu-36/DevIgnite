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
    let candidates = [".devigniterc", ".devigniterc.json", ".devignite.json"];
    for name in &candidates {
        let p = dir.join(name);
        if p.exists() {
            return Some(p);
        }
    }
    None
}

pub fn parse_project_config(file_path: &Path) -> Result<ProjectConfig> {
    let content = std::fs::read_to_string(file_path)?;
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
