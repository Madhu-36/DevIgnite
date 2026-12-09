use crate::error::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize)]
pub struct DiagnosticReport {
    pub symlink_healthy: bool,
    pub symlink_target: Option<String>,
    pub devignite_in_path: bool,
    pub permissions_ok: bool,
    pub error_details: Vec<String>,
    pub auto_fix_available: bool,
    pub windows_developer_mode: bool,
    pub health_score: u8,
    pub is_healthy: bool,
}

pub fn calculate_health_score(
    symlink_healthy: bool,
    devignite_in_path: bool,
    permissions_ok: bool,
    collision_count: usize,
    empty_dirs_count: usize,
) -> u8 {
    let mut score: u8 = 100;
    if !symlink_healthy {
        score = score.saturating_sub(30);
    }
    if !devignite_in_path {
        score = score.saturating_sub(25);
    }
    if !permissions_ok {
        score = score.saturating_sub(30);
    }
    score = score.saturating_sub((collision_count.min(3) * 5) as u8);
    score = score.saturating_sub((empty_dirs_count.min(3) * 5) as u8);
    score
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AutoFixResult {
    pub fixed_items: Vec<String>,
    pub remaining_errors: Vec<String>,
    pub success: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VulnerabilityAlert {
    pub tool_name: String,
    pub version: String,
    pub severity: String,
    pub title: String,
    pub recommendation: String,
}

pub fn check_runtime_advisories(tool: &str, version: &str) -> Vec<VulnerabilityAlert> {
    let mut alerts = Vec::new();

    if tool.eq_ignore_ascii_case("node")
        && (version.starts_with("14.") || version.starts_with("16."))
    {
        alerts.push(VulnerabilityAlert {
            tool_name: tool.into(),
            version: version.into(),
            severity: "High".into(),
            title: "End-of-Life Node.js Release".into(),
            recommendation: "Node.js v14/v16 has reached EOL. Upgrade to v20 LTS.".into(),
        });
    }

    if tool.eq_ignore_ascii_case("python")
        && (version.starts_with("2.") || version.starts_with("3.7") || version.starts_with("3.8"))
    {
        alerts.push(VulnerabilityAlert {
            tool_name: tool.into(),
            version: version.into(),
            severity: "High".into(),
            title: "End-of-Life Python Release".into(),
            recommendation:
                "Python 2.x/3.7/3.8 no longer receives security patches. Upgrade to 3.11 or 3.12."
                    .into(),
        });
    }

    alerts
}

pub fn check_in_path(bin_dir: &std::path::Path) -> bool {
    let bin_str = bin_dir.to_string_lossy().to_lowercase();
    std::env::var("PATH")
        .map(|val| {
            std::env::split_paths(&val)
                .any(|p| p.to_string_lossy().to_lowercase().contains(&bin_str))
        })
        .unwrap_or(false)
}

pub fn check_directory_writable(dir: &std::path::Path) -> bool {
    if !dir.exists() {
        return dir.parent().map(check_directory_writable).unwrap_or(false);
    }
    let probe = dir.join(".devignite_write_probe.tmp");
    match std::fs::write(&probe, b"ok") {
        Ok(_) => {
            let _ = std::fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

pub fn resolve_first_symlink_target(bin_dir: &std::path::Path) -> Option<String> {
    let entries = std::fs::read_dir(bin_dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if let Ok(target) = std::fs::read_link(&path) {
            return Some(format!(
                "{} -> {}",
                entry.file_name().to_string_lossy(),
                target.display()
            ));
        }
    }
    None
}

pub fn run_diagnostics(bin_dir: &PathBuf) -> Result<DiagnosticReport> {
    let mut broken_symlinks = Vec::new();
    let mut permission_issues = Vec::new();
    let mut path_collisions = Vec::new();

    if bin_dir.exists() {
        if let Ok(entries) = std::fs::read_dir(bin_dir) {
            for entry in entries.flatten() {
                if let Ok(file_type) = entry.file_type() {
                    if file_type.is_symlink() {
                        let path = entry.path();
                        if !path.exists() {
                            broken_symlinks.push(path.to_string_lossy().into_owned());
                        }
                    }
                }
            }
        }
        if !check_directory_writable(bin_dir) {
            permission_issues.push(format!("Directory not writable: {}", bin_dir.display()));
        }
    }

    let devignite_in_path = check_in_path(bin_dir);
    let bin_str = bin_dir.to_string_lossy().to_lowercase();
    if let Ok(path_val) = std::env::var("PATH") {
        for entry in std::env::split_paths(&path_val) {
            let entry_str = entry.to_string_lossy().to_lowercase();
            if entry_str == bin_str {
                break;
            }
            if !entry_str.contains(".devignite")
                && (entry_str.contains("nodejs")
                    || entry_str.contains("python")
                    || entry_str.contains("go\\bin")
                    || entry_str.contains("go/bin"))
            {
                path_collisions.push(entry.to_string_lossy().into_owned());
            }
        }
    }

    let permissions_ok = permission_issues.is_empty();
    let is_healthy = broken_symlinks.is_empty() && permissions_ok && path_collisions.is_empty();

    let mut error_details = Vec::new();
    if !broken_symlinks.is_empty() {
        error_details.push(format!("Broken symlinks detected: {:?}", broken_symlinks));
    }
    for issue in &permission_issues {
        error_details.push(issue.clone());
    }
    if !path_collisions.is_empty() {
        error_details.push(format!(
            "Global PATH entries shadow DevIgnite: {:?}",
            path_collisions
        ));
    }

    let empty_dirs_count = if let Some(runtimes_dir) = bin_dir.parent().map(|p| p.join("runtimes"))
    {
        let empty_dirs = detect_empty_runtime_dirs(&runtimes_dir);
        let count = empty_dirs.len();
        if !empty_dirs.is_empty() {
            error_details.push(format!(
                "Empty runtime directories detected: {:?}",
                empty_dirs
            ));
        }
        count
    } else {
        0
    };

    let symlink_healthy = broken_symlinks.is_empty();
    let health_score = calculate_health_score(
        symlink_healthy,
        devignite_in_path,
        permissions_ok,
        path_collisions.len(),
        empty_dirs_count,
    );

    #[cfg(windows)]
    let windows_developer_mode = {
        use winreg::enums::HKEY_LOCAL_MACHINE;
        use winreg::RegKey;
        RegKey::predef(HKEY_LOCAL_MACHINE)
            .open_subkey("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\AppModelUnlock")
            .and_then(|k| k.get_value::<u32, _>("AllowDevelopmentWithoutDevLicense"))
            .map(|val| val == 1)
            .unwrap_or(false)
    };
    #[cfg(not(windows))]
    let windows_developer_mode = true;

    let symlink_target = resolve_first_symlink_target(bin_dir);

    Ok(DiagnosticReport {
        symlink_healthy,
        symlink_target,
        devignite_in_path,
        permissions_ok,
        error_details,
        auto_fix_available: !broken_symlinks.is_empty(),
        windows_developer_mode,
        health_score,
        is_healthy,
    })
}

pub fn fix_broken_symlinks(bin_dir: &PathBuf) -> Result<AutoFixResult> {
    let mut fixed_items = Vec::new();
    let mut remaining_errors = Vec::new();

    if bin_dir.exists() {
        if let Ok(entries) = std::fs::read_dir(bin_dir) {
            for entry in entries.flatten() {
                if let Ok(file_type) = entry.file_type() {
                    if file_type.is_symlink() {
                        let path = entry.path();
                        if !path.exists() {
                            // Attempt removal of broken symlink
                            let path_str = path.to_string_lossy().to_string();
                            if let Err(e) = std::fs::remove_file(&path) {
                                remaining_errors
                                    .push(format!("Failed to remove {}: {}", path_str, e));
                            } else {
                                fixed_items.push(path_str);
                            }
                        }
                    }
                }
            }
        }
    }

    let success = remaining_errors.is_empty();
    Ok(AutoFixResult {
        fixed_items,
        remaining_errors,
        success,
    })
}

pub fn detect_empty_runtime_dirs(runtimes_dir: &std::path::Path) -> Vec<String> {
    let mut empty_dirs = Vec::new();
    if !runtimes_dir.exists() {
        return empty_dirs;
    }

    if let Ok(tools) = std::fs::read_dir(runtimes_dir) {
        for tool_entry in tools.flatten() {
            let tool_path = tool_entry.path();
            if !tool_path.is_dir() {
                continue;
            }
            if let Ok(versions) = std::fs::read_dir(&tool_path) {
                for ver_entry in versions.flatten() {
                    let ver_path = ver_entry.path();
                    if ver_path.is_dir() {
                        let is_empty = std::fs::read_dir(&ver_path)
                            .map(|mut d| d.next().is_none())
                            .unwrap_or(false);
                        if is_empty {
                            empty_dirs.push(ver_path.to_string_lossy().into_owned());
                        }
                    }
                }
            }
        }
    }

    empty_dirs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_check_runtime_advisories_eol_node() {
        let alerts = check_runtime_advisories("node", "14.21.3");
        assert_eq!(alerts.len(), 1);
        assert_eq!(alerts[0].severity, "High");
        assert!(alerts[0].title.contains("End-of-Life"));

        let secure = check_runtime_advisories("node", "20.11.0");
        assert!(secure.is_empty());
    }

    #[test]
    fn test_check_runtime_advisories_eol_python() {
        let alerts = check_runtime_advisories("python", "3.7.9");
        assert_eq!(alerts.len(), 1);
        assert_eq!(alerts[0].severity, "High");

        let secure = check_runtime_advisories("python", "3.12.1");
        assert!(secure.is_empty());
    }

    #[test]
    fn test_check_directory_writable_temp() {
        let temp = std::env::temp_dir().join("devignite_doctor_perm_test");
        let _ = std::fs::create_dir_all(&temp);
        assert!(check_directory_writable(&temp));
        let _ = std::fs::remove_dir_all(&temp);
    }

    #[test]
    fn test_detect_empty_runtime_dirs() {
        let temp = std::env::temp_dir().join("devignite_doctor_empty_rt_test");
        let _ = std::fs::remove_dir_all(&temp);
        let empty_ver = temp.join("node").join("20.11.0");
        let populated_ver = temp.join("python").join("3.12.1");
        std::fs::create_dir_all(&empty_ver).unwrap();
        std::fs::create_dir_all(&populated_ver).unwrap();
        std::fs::write(populated_ver.join("python.exe"), b"bin").unwrap();

        let empty = detect_empty_runtime_dirs(&temp);
        assert_eq!(empty.len(), 1);
        assert!(empty[0].contains("20.11.0"));

        let _ = std::fs::remove_dir_all(&temp);
    }

    #[test]
    fn test_calculate_health_score() {
        assert_eq!(calculate_health_score(true, true, true, 0, 0), 100);
        assert_eq!(calculate_health_score(false, true, true, 0, 0), 70);
        assert_eq!(calculate_health_score(false, false, false, 3, 3), 0);
        assert_eq!(calculate_health_score(true, false, true, 1, 0), 70);
    }
}
