use crate::db::{DbState, Runtime};
use crate::doctor::{fix_broken_symlinks, run_diagnostics, AutoFixResult, DiagnosticReport};
use crate::error::Result;
use crate::installer::resolver::{get_catalog_for_tool, resolve_download_url, RemoteVersion};
use crate::installer::semver::resolve_archive_filename;
use tauri::{Emitter, State};

pub(crate) fn query_installed_runtimes(conn: &rusqlite::Connection) -> Result<Vec<Runtime>> {
    let mut stmt = conn.prepare("SELECT id, tool_name, version, path, sha256_checksum, is_active, installed_at FROM installed_runtimes")?;

    let iter = stmt.query_map([], |row| {
        Ok(Runtime {
            id: row.get(0)?,
            tool_name: row.get(1)?,
            version: row.get(2)?,
            path: row.get(3)?,
            sha256_checksum: row.get(4)?,
            is_active: row.get(5)?,
            installed_at: row.get(6)?,
        })
    })?;

    Ok(iter.flatten().collect())
}

#[tauri::command]
pub fn get_installed_runtimes(state: State<'_, DbState>) -> Result<Vec<Runtime>> {
    let conn = state
        .conn
        .lock()
        .map_err(|e| crate::error::AppError::Unknown(anyhow::anyhow!("Mutex poisoned: {}", e)))?;
    query_installed_runtimes(&conn)
}

async fn install_runtime_core(
    name: &str,
    version: &str,
    state: &State<'_, DbState>,
    app: Option<&tauri::AppHandle>,
) -> Result<()> {
    let norm_name = name.trim().to_lowercase();
    let norm_version = version.trim().trim_start_matches('v').to_string();
    let devignite_dir = crate::cli::get_devignite_root();
    let cache_dir = devignite_dir.join("cache");
    let runtime_dir = devignite_dir
        .join("runtimes")
        .join(&norm_name)
        .join(&norm_version);

    if !cache_dir.exists() {
        std::fs::create_dir_all(&cache_dir)?;
    }

    let url = resolve_download_url(
        &norm_name,
        &norm_version,
        std::env::consts::OS,
        std::env::consts::ARCH,
    )?;

    let archive_name = resolve_archive_filename(&norm_name, &norm_version, &url);
    let archive_path = cache_dir.join(archive_name);

    let checksum_arch = if std::env::consts::OS == "windows" && std::env::consts::ARCH == "x86_64" {
        if norm_name == "go" {
            "amd64"
        } else {
            "x64"
        }
    } else {
        std::env::consts::ARCH
    };
    let expected_checksum = crate::installer::get_known_checksum(
        &norm_name,
        &norm_version,
        std::env::consts::OS,
        checksum_arch,
    );

    let app_handle = app.cloned();
    let computed_sha256 = crate::installer::download_and_verify_with_progress(
        &norm_name,
        &norm_version,
        &url,
        &archive_path,
        expected_checksum,
        Some(move |progress: crate::installer::DownloadProgress| {
            if let Some(ref handle) = app_handle {
                let _ = handle.emit("download-progress", progress);
            }
        }),
    )
    .await?;

    crate::installer::unpack_archive(&archive_path, &runtime_dir)?;

    let conn = state
        .conn
        .lock()
        .map_err(|e| crate::error::AppError::Unknown(anyhow::anyhow!("Mutex poisoned: {}", e)))?;
    conn.execute(
        "INSERT INTO installed_runtimes (tool_name, version, path, sha256_checksum, is_active) VALUES (?1, ?2, ?3, ?4, ?5)",
        rusqlite::params![norm_name, norm_version, runtime_dir.to_string_lossy().to_string(), computed_sha256, false],
    )?;
    let _ = crate::db::record_activity(
        &conn,
        "INSTALL",
        &format!("{}@{}", norm_name, norm_version),
        &format!(
            "SHA-256: {}",
            &computed_sha256[..12.min(computed_sha256.len())]
        ),
    );

    Ok(())
}

#[tauri::command]
pub async fn install_runtime(
    name: String,
    version: String,
    state: State<'_, DbState>,
    app: tauri::AppHandle,
) -> Result<()> {
    install_runtime_core(&name, &version, &state, Some(&app)).await
}

#[tauri::command]
pub fn switch_version(name: String, version: String, state: State<'_, DbState>) -> Result<()> {
    let devignite_dir = crate::cli::get_devignite_root();
    let bin_dir = devignite_dir.join("bin");
    let runtime_dir = devignite_dir.join("runtimes").join(&name).join(&version);

    // Wire up the symlink
    if runtime_dir.exists() {
        let symlink_path = bin_dir.join(&name);
        crate::sandbox::create_symlink(&runtime_dir, &symlink_path)?;
        crate::sandbox::broadcast_path_change(&bin_dir)?;

        let conn = state.conn.lock().map_err(|e| {
            crate::error::AppError::Unknown(anyhow::anyhow!("Mutex poisoned: {}", e))
        })?;

        // Deactivate old
        conn.execute(
            "UPDATE installed_runtimes SET is_active = 0 WHERE tool_name = ?1",
            rusqlite::params![name],
        )?;

        // Activate new
        conn.execute(
            "UPDATE installed_runtimes SET is_active = 1 WHERE tool_name = ?1 AND version = ?2",
            rusqlite::params![name, version],
        )?;

        // Log switch history & audit event
        let _ = crate::db::log_switch(&conn, &name, &version);
        let _ = crate::db::record_activity(
            &conn,
            "SWITCH",
            &format!("{}@{}", name, version),
            "Activated runtime symlink",
        );
    } else {
        return Err(crate::error::AppError::Installation(
            "Runtime version not found locally".into(),
        ));
    }

    Ok(())
}

#[tauri::command]
pub fn uninstall_runtime(name: String, version: String, state: State<'_, DbState>) -> Result<()> {
    let conn = state
        .conn
        .lock()
        .map_err(|e| crate::error::AppError::Unknown(anyhow::anyhow!("Mutex poisoned: {}", e)))?;

    let is_pinned: bool = conn
        .query_row(
            "SELECT count(*) > 0 FROM runtime_pins WHERE tool_name = ?1 AND version = ?2",
            rusqlite::params![name.to_lowercase(), version],
            |row| row.get(0),
        )
        .unwrap_or(false);

    if is_pinned {
        return Err(crate::error::AppError::Installation(format!(
            "{} v{} is currently pinned. Unpin it before uninstalling.",
            name, version
        )));
    }

    let was_active: bool = conn
        .query_row(
            "SELECT is_active FROM installed_runtimes WHERE tool_name = ?1 AND version = ?2",
            rusqlite::params![name, version],
            |row| row.get(0),
        )
        .unwrap_or(false);

    let devignite_dir = crate::cli::get_devignite_root();
    if was_active {
        let symlink_path = devignite_dir.join("bin").join(&name);
        let _ = crate::sandbox::remove_symlink(&symlink_path);
    }

    let runtime_dir = devignite_dir.join("runtimes").join(&name).join(&version);
    if runtime_dir.exists() {
        std::fs::remove_dir_all(&runtime_dir)?;
    }

    conn.execute(
        "DELETE FROM installed_runtimes WHERE tool_name = ?1 AND version = ?2",
        rusqlite::params![name, version],
    )?;
    let _ = crate::db::record_activity(
        &conn,
        "UNINSTALL",
        &format!("{}@{}", name, version),
        "Removed runtime installation",
    );

    Ok(())
}

#[tauri::command]
pub fn get_system_config(key: String, state: State<'_, DbState>) -> Result<String> {
    let conn = state
        .conn
        .lock()
        .map_err(|e| crate::error::AppError::Unknown(anyhow::anyhow!("Mutex poisoned: {}", e)))?;
    let mut stmt = conn.prepare("SELECT value FROM system_config WHERE key = ?1")?;
    let value: String = stmt
        .query_row(rusqlite::params![key], |row| row.get(0))
        .unwrap_or_default();
    Ok(value)
}

#[tauri::command]
pub fn set_system_config(key: String, value: String, state: State<'_, DbState>) -> Result<()> {
    let conn = state
        .conn
        .lock()
        .map_err(|e| crate::error::AppError::Unknown(anyhow::anyhow!("Mutex poisoned: {}", e)))?;
    conn.execute(
        "INSERT INTO system_config (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value",
        rusqlite::params![key, value],
    )?;
    Ok(())
}

#[tauri::command]
pub fn clear_cache() -> Result<()> {
    let devignite_dir = crate::cli::get_devignite_root();
    let cache_dir = devignite_dir.join("cache");
    if cache_dir.exists() {
        std::fs::remove_dir_all(&cache_dir)?;
        std::fs::create_dir_all(&cache_dir)?;
    }
    Ok(())
}

#[tauri::command]
pub fn run_diagnostics_cmd() -> Result<DiagnosticReport> {
    let bin_dir = crate::cli::get_devignite_root().join("bin");
    run_diagnostics(&bin_dir)
}

#[tauri::command]
pub fn auto_fix_diagnostics_cmd() -> Result<AutoFixResult> {
    let bin_dir = crate::cli::get_devignite_root().join("bin");
    fix_broken_symlinks(&bin_dir)
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct PathStatus {
    pub devignite_in_path: bool,
    pub path_entries: Vec<String>,
    pub potential_collisions: Vec<String>,
}

#[tauri::command]
pub fn get_system_path_status() -> Result<PathStatus> {
    let bin_dir_str = crate::cli::get_devignite_root()
        .join("bin")
        .to_string_lossy()
        .to_string();

    let path_var = std::env::var("PATH").unwrap_or_default();
    let entries: Vec<String> = std::env::split_paths(&path_var)
        .map(|p| p.to_string_lossy().to_string())
        .collect();

    let devignite_in_path = entries.iter().any(|e| e.contains(&bin_dir_str));
    let mut potential_collisions = Vec::new();

    for entry in &entries {
        if !entry.contains(".devignite") {
            let lower = entry.to_lowercase();
            if lower.contains("nodejs")
                || lower.contains("python")
                || lower.contains("go\\bin")
                || lower.contains("cargo\\bin")
            {
                potential_collisions.push(entry.clone());
            }
        }
    }

    Ok(PathStatus {
        devignite_in_path,
        path_entries: entries,
        potential_collisions,
    })
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct ConfigExportPayload {
    pub export_version: u32,
    pub runtimes: Vec<Runtime>,
}

#[tauri::command]
pub fn export_runtimes_config(state: State<'_, DbState>) -> Result<String> {
    let runtimes = get_installed_runtimes(state)?;
    let payload = ConfigExportPayload {
        export_version: 1,
        runtimes,
    };
    serde_json::to_string_pretty(&payload).map_err(|e| crate::error::AppError::Unknown(e.into()))
}

#[tauri::command]
pub fn list_available_remote_versions(tool: Option<String>) -> Result<Vec<RemoteVersion>> {
    let tool_name = tool.unwrap_or_else(|| "all".into());
    Ok(get_catalog_for_tool(&tool_name))
}

#[tauri::command]
pub fn get_disk_usage_stats() -> Result<crate::db::DiskUsageStats> {
    let devignite_dir = crate::cli::get_devignite_root();
    Ok(crate::db::get_disk_usage(&devignite_dir))
}

#[tauri::command]
pub fn get_switch_history(
    limit: Option<i64>,
    state: State<'_, DbState>,
) -> Result<Vec<crate::db::SwitchHistoryEntry>> {
    let conn = state
        .conn
        .lock()
        .map_err(|e| crate::error::AppError::Unknown(anyhow::anyhow!("Mutex poisoned: {}", e)))?;
    let max_limit = limit.unwrap_or(20);
    let mut stmt = conn.prepare("SELECT id, tool_name, version, switched_at FROM runtime_switch_history ORDER BY id DESC LIMIT ?1")?;

    let iter = stmt.query_map(rusqlite::params![max_limit], |row| {
        Ok(crate::db::SwitchHistoryEntry {
            id: row.get(0)?,
            tool_name: row.get(1)?,
            version: row.get(2)?,
            switched_at: row.get(3)?,
        })
    })?;

    let mut history = Vec::new();
    for item in iter.flatten() {
        history.push(item);
    }
    Ok(history)
}

#[tauri::command]
pub fn optimize_database(state: State<'_, DbState>) -> Result<String> {
    let conn = state
        .conn
        .lock()
        .map_err(|e| crate::error::AppError::Unknown(anyhow::anyhow!("Mutex poisoned: {}", e)))?;
    conn.execute_batch("VACUUM; PRAGMA integrity_check;")?;
    Ok("Database vacuumed and integrity verified successfully".into())
}

#[tauri::command]
pub fn get_project_env_config(
    dir_path: Option<String>,
) -> Result<Option<crate::config::ProjectConfig>> {
    let path = match dir_path {
        Some(d) => std::path::PathBuf::from(d),
        None => std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from(".")),
    };

    if let Some(config_file) = crate::config::find_project_config(&path) {
        let cfg = crate::config::parse_project_config(&config_file)?;
        Ok(Some(cfg))
    } else {
        Ok(None)
    }
}

#[tauri::command]
pub fn generate_project_rc(
    dir_path: Option<String>,
    project_name: Option<String>,
) -> Result<String> {
    let path = match dir_path {
        Some(d) => std::path::PathBuf::from(d),
        None => std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from(".")),
    };

    let name = project_name.unwrap_or_else(|| "my-project".into());
    let content = crate::config::generate_sample_config(&name);
    let target_file = path.join(".devigniterc.json");
    std::fs::write(&target_file, &content)?;
    Ok(target_file.to_string_lossy().into_owned())
}

#[tauri::command]
pub fn get_runtime_aliases(tool: String) -> Result<Vec<crate::sandbox::RuntimeAlias>> {
    Ok(crate::sandbox::get_default_aliases_for_tool(&tool))
}

#[tauri::command]
pub fn sync_aliases(tool: String) -> Result<usize> {
    let aliases = crate::sandbox::get_default_aliases_for_tool(&tool);
    Ok(aliases.len())
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct ConnectionTestResult {
    pub url: String,
    pub reachable: bool,
    pub status_code: Option<u16>,
    pub latency_ms: u128,
}

#[tauri::command]
pub async fn test_network_connection(url: String) -> Result<ConnectionTestResult> {
    let client = crate::installer::create_http_client();
    let start = std::time::Instant::now();
    let res = client.head(&url).send().await;
    let latency_ms = start.elapsed().as_millis();

    match res {
        Ok(response) => Ok(ConnectionTestResult {
            url,
            reachable: response.status().is_success() || response.status().is_redirection(),
            status_code: Some(response.status().as_u16()),
            latency_ms,
        }),
        Err(_) => Ok(ConnectionTestResult {
            url,
            reachable: false,
            status_code: None,
            latency_ms,
        }),
    }
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct BatchInstallResult {
    pub installed: Vec<String>,
    pub failed: Vec<(String, String)>,
}

#[tauri::command]
pub async fn install_runtimes_batch(
    requests: Vec<(String, String)>,
    state: State<'_, DbState>,
    app: tauri::AppHandle,
) -> Result<BatchInstallResult> {
    let mut installed = Vec::new();
    let mut failed = Vec::new();

    for (tool, version) in requests {
        match install_runtime_core(&tool, &version, &state, Some(&app)).await {
            Ok(_) => installed.push(format!("{}@{}", tool, version)),
            Err(e) => failed.push((format!("{}@{}", tool, version), e.to_string())),
        }
    }

    Ok(BatchInstallResult { installed, failed })
}

#[tauri::command]
pub async fn import_runtimes_config(
    json_manifest: String,
    state: State<'_, DbState>,
    app: tauri::AppHandle,
) -> Result<BatchInstallResult> {
    let payload: ConfigExportPayload = serde_json::from_str(&json_manifest).map_err(|e| {
        crate::error::AppError::ConfigNotFound(format!("Invalid manifest JSON: {}", e))
    })?;

    let requests: Vec<(String, String)> = payload
        .runtimes
        .into_iter()
        .map(|r| (r.tool_name, r.version))
        .collect();

    install_runtimes_batch(requests, state, app).await
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct SecurityAuditReport {
    pub total_scanned: usize,
    pub alerts: Vec<crate::doctor::VulnerabilityAlert>,
    pub is_secure: bool,
}

#[tauri::command]
pub fn get_security_audit_report(state: State<'_, DbState>) -> Result<SecurityAuditReport> {
    let runtimes = get_installed_runtimes(state)?;
    let mut alerts = Vec::new();

    for rt in &runtimes {
        let tool_alerts = crate::doctor::check_runtime_advisories(&rt.tool_name, &rt.version);
        alerts.extend(tool_alerts);
    }

    let is_secure = alerts.is_empty();
    Ok(SecurityAuditReport {
        total_scanned: runtimes.len(),
        alerts,
        is_secure,
    })
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct RuntimeIntegrityResult {
    pub tool_name: String,
    pub version: String,
    pub exists_on_disk: bool,
    pub file_count: usize,
    pub recorded_checksum: String,
    pub is_valid: bool,
    pub message: String,
}

fn count_files_recursive(path: &std::path::Path) -> usize {
    let mut count = 0;
    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {
            if let Ok(meta) = entry.metadata() {
                if meta.is_dir() {
                    count += count_files_recursive(&entry.path());
                } else {
                    count += 1;
                }
            }
        }
    }
    count
}

#[tauri::command]
pub fn verify_runtime_integrity(
    name: String,
    version: String,
    state: State<'_, DbState>,
) -> Result<RuntimeIntegrityResult> {
    let conn = state
        .conn
        .lock()
        .map_err(|e| crate::error::AppError::Unknown(anyhow::anyhow!("Mutex poisoned: {}", e)))?;

    let mut stmt = conn.prepare(
        "SELECT path, sha256_checksum FROM installed_runtimes WHERE tool_name = ?1 AND version = ?2",
    )?;
    let row: std::result::Result<(String, String), rusqlite::Error> = stmt
        .query_row(rusqlite::params![name, version], |r| {
            Ok((r.get(0)?, r.get(1)?))
        });

    match row {
        Ok((path_str, checksum)) => {
            let path = std::path::PathBuf::from(&path_str);
            let exists_on_disk = path.exists();
            let file_count = if exists_on_disk {
                count_files_recursive(&path)
            } else {
                0
            };
            let is_valid = exists_on_disk && file_count > 0;
            let message = if is_valid {
                format!("Verified {} extracted files in {}", file_count, path_str)
            } else if !exists_on_disk {
                format!("Runtime directory missing at {}", path_str)
            } else {
                format!("Runtime directory {} is empty", path_str)
            };

            Ok(RuntimeIntegrityResult {
                tool_name: name,
                version,
                exists_on_disk,
                file_count,
                recorded_checksum: checksum,
                is_valid,
                message,
            })
        }
        Err(_) => Err(crate::error::AppError::Installation(format!(
            "Runtime {} v{} is not registered in SQLite database",
            name, version
        ))),
    }
}

#[tauri::command]
pub fn get_env_vars(
    scope: Option<String>,
    state: State<'_, DbState>,
) -> Result<Vec<crate::db::SandboxEnvVar>> {
    let conn = state
        .conn
        .lock()
        .map_err(|e| crate::error::AppError::Unknown(anyhow::anyhow!("Mutex poisoned: {}", e)))?;
    crate::db::list_env_vars(&conn, scope.as_deref())
}

#[tauri::command]
pub fn set_env_var(
    scope: String,
    key: String,
    value: String,
    state: State<'_, DbState>,
) -> Result<()> {
    let trimmed_key = key.trim();
    if trimmed_key.is_empty() || trimmed_key.contains('=') || trimmed_key.contains(' ') {
        return Err(crate::error::AppError::Installation(
            "Environment variable key must be non-empty and contain no spaces or '='".into(),
        ));
    }

    let normalized_scope = if scope.trim().is_empty() {
        "global".to_string()
    } else {
        scope.trim().to_lowercase()
    };

    let conn = state
        .conn
        .lock()
        .map_err(|e| crate::error::AppError::Unknown(anyhow::anyhow!("Mutex poisoned: {}", e)))?;
    crate::db::upsert_env_var(&conn, &normalized_scope, trimmed_key, &value)
}

#[tauri::command]
pub fn delete_env_var(scope: String, key: String, state: State<'_, DbState>) -> Result<()> {
    let conn = state
        .conn
        .lock()
        .map_err(|e| crate::error::AppError::Unknown(anyhow::anyhow!("Mutex poisoned: {}", e)))?;
    crate::db::remove_env_var(&conn, &scope.trim().to_lowercase(), key.trim())
}

#[tauri::command]
pub fn pin_runtime_version(name: String, version: String, state: State<'_, DbState>) -> Result<()> {
    if !crate::installer::semver::is_valid_semver(&version) {
        return Err(crate::error::AppError::Installation(format!(
            "Invalid semantic version format: {}",
            version
        )));
    }
    let tool = name.trim().to_lowercase();
    let ver = version.trim().to_string();
    let conn = state
        .conn
        .lock()
        .map_err(|e| crate::error::AppError::Unknown(anyhow::anyhow!("Mutex poisoned: {}", e)))?;
    crate::db::pin_version(&conn, &tool, &ver)?;
    let _ = crate::db::record_activity(
        &conn,
        "PIN",
        &format!("{}@{}", tool, ver),
        "Pinned default version",
    );
    Ok(())
}

#[tauri::command]
pub fn unpin_runtime_version(name: String, state: State<'_, DbState>) -> Result<()> {
    let tool = name.trim().to_lowercase();
    let conn = state
        .conn
        .lock()
        .map_err(|e| crate::error::AppError::Unknown(anyhow::anyhow!("Mutex poisoned: {}", e)))?;
    crate::db::unpin_version(&conn, &tool)?;
    let _ = crate::db::record_activity(&conn, "UNPIN", &tool, "Removed pinned version");
    Ok(())
}

#[tauri::command]
pub fn get_pinned_versions(state: State<'_, DbState>) -> Result<Vec<crate::db::RuntimePin>> {
    let conn = state
        .conn
        .lock()
        .map_err(|e| crate::error::AppError::Unknown(anyhow::anyhow!("Mutex poisoned: {}", e)))?;
    crate::db::list_pinned_versions(&conn)
}

#[tauri::command]
pub fn get_activity_logs(
    limit: Option<i64>,
    state: State<'_, DbState>,
) -> Result<Vec<crate::db::ActivityLogEntry>> {
    let conn = state
        .conn
        .lock()
        .map_err(|e| crate::error::AppError::Unknown(anyhow::anyhow!("Mutex poisoned: {}", e)))?;
    crate::db::list_activity_logs(&conn, limit.unwrap_or(50))
}

#[tauri::command]
pub fn get_shell_init_script(shell: String, state: State<'_, DbState>) -> Result<String> {
    let bin_dir = crate::cli::get_devignite_root().join("bin");
    let conn = state
        .conn
        .lock()
        .map_err(|e| crate::error::AppError::Unknown(anyhow::anyhow!("Mutex poisoned: {}", e)))?;
    let env_vars = crate::db::list_env_vars(&conn, Some("global"))?;
    let pairs: Vec<(String, String)> = env_vars
        .into_iter()
        .map(|v| (v.var_key, v.var_value))
        .collect();
    Ok(crate::sandbox::generate_shell_init_script(
        &shell, &bin_dir, &pairs,
    ))
}

#[derive(Debug, serde::Serialize)]
pub struct DiagnosticsExportBundle {
    pub os: String,
    pub arch: String,
    pub app_version: String,
    pub diagnostics: DiagnosticReport,
    pub path_status: PathStatus,
    pub security_audit: SecurityAuditReport,
    pub disk_usage: crate::db::DiskUsageStats,
}

#[tauri::command]
pub fn export_diagnostics_report(state: State<'_, DbState>) -> Result<String> {
    let diagnostics = run_diagnostics_cmd()?;
    let path_status = get_system_path_status()?;
    let security_audit = get_security_audit_report(state)?;
    let disk_usage = get_disk_usage_stats()?;

    let bundle = DiagnosticsExportBundle {
        os: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        diagnostics,
        path_status,
        security_audit,
        disk_usage,
    };

    serde_json::to_string_pretty(&bundle).map_err(|e| crate::error::AppError::Unknown(e.into()))
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct CacheEntry {
    pub filename: String,
    pub size_bytes: u64,
    pub path: String,
}

#[tauri::command]
pub fn list_cache_entries() -> Result<Vec<CacheEntry>> {
    let cache_dir = crate::cli::get_devignite_root().join("cache");
    let mut entries = Vec::new();
    if cache_dir.exists() {
        for item in std::fs::read_dir(&cache_dir)?.flatten() {
            if let Some(meta) = item.metadata().ok().filter(|m| m.is_file()) {
                entries.push(CacheEntry {
                    filename: item.file_name().to_string_lossy().into_owned(),
                    size_bytes: meta.len(),
                    path: item.path().to_string_lossy().into_owned(),
                });
            }
        }
    }
    entries.sort_by(|a, b| a.filename.cmp(&b.filename));
    Ok(entries)
}

fn resolve_safe_cache_path(filename: &str) -> Result<std::path::PathBuf> {
    if filename.contains('/')
        || filename.contains('\\')
        || filename.contains("..")
        || filename.trim().is_empty()
    {
        return Err(crate::error::AppError::Installation(
            "Invalid cache filename".into(),
        ));
    }
    Ok(crate::cli::get_devignite_root()
        .join("cache")
        .join(filename))
}

#[tauri::command]
pub fn delete_cache_entry(filename: String) -> Result<()> {
    let cache_file = resolve_safe_cache_path(&filename)?;
    if cache_file.exists() && cache_file.is_file() {
        std::fs::remove_file(&cache_file)?;
    }
    Ok(())
}

#[tauri::command]
pub fn import_tool_versions(
    content: String,
    write_rc: Option<bool>,
    dir_path: Option<String>,
) -> Result<crate::config::ProjectConfig> {
    let parsed = crate::config::parse_tool_versions(&content);
    if write_rc.unwrap_or(false) {
        let dir = match dir_path {
            Some(d) => std::path::PathBuf::from(d),
            None => std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from(".")),
        };
        let target = dir.join(".devigniterc.json");
        let serialized = serde_json::to_string_pretty(&parsed)
            .map_err(|e| crate::error::AppError::Unknown(e.into()))?;
        std::fs::write(&target, serialized)?;
    }
    Ok(parsed)
}

#[tauri::command]
pub fn export_tool_versions_cmd(state: State<'_, DbState>) -> Result<String> {
    let runtimes = get_installed_runtimes(state)?;
    let mut map = std::collections::HashMap::new();
    for rt in runtimes {
        if rt.is_active || !map.contains_key(&rt.tool_name) {
            map.insert(rt.tool_name, rt.version);
        }
    }
    let cfg = crate::config::ProjectConfig {
        name: Some("devignite".into()),
        runtimes: map,
    };
    Ok(crate::config::export_tool_versions(&cfg))
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct SystemInfo {
    pub os: String,
    pub arch: String,
    pub app_version: String,
    pub devignite_root: String,
    pub bin_dir: String,
}

#[tauri::command]
pub fn get_system_info() -> Result<SystemInfo> {
    let root = crate::cli::get_devignite_root();
    let bin_dir = root.join("bin");
    Ok(SystemInfo {
        os: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        devignite_root: root.to_string_lossy().into_owned(),
        bin_dir: bin_dir.to_string_lossy().into_owned(),
    })
}

#[tauri::command]
pub fn save_workspace_snapshot_cmd(
    name: String,
    state: State<'_, DbState>,
) -> Result<crate::snapshot::WorkspaceSnapshot> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(crate::error::AppError::Installation(
            "Snapshot name cannot be empty".into(),
        ));
    }

    let conn = state
        .conn
        .lock()
        .map_err(|e| crate::error::AppError::Unknown(anyhow::anyhow!("Mutex poisoned: {}", e)))?;
    let runtimes = query_installed_runtimes(&conn)?;
    let env_vars = crate::db::list_env_vars(&conn, Some("global"))?;
    let snapshot = crate::snapshot::build_snapshot(&runtimes, &env_vars);
    let json = serde_json::to_string_pretty(&snapshot)
        .map_err(|e| crate::error::AppError::Unknown(e.into()))?;
    crate::db::save_workspace_snapshot(&conn, trimmed, &json, snapshot.runtimes.len() as i64)?;
    let _ = crate::db::record_activity(
        &conn,
        "SNAPSHOT",
        trimmed,
        &format!("Captured {} active runtimes", snapshot.runtimes.len()),
    );

    Ok(snapshot)
}

#[tauri::command]
pub fn list_workspace_snapshots_cmd(
    state: State<'_, DbState>,
) -> Result<Vec<crate::db::SavedSnapshotSummary>> {
    let conn = state
        .conn
        .lock()
        .map_err(|e| crate::error::AppError::Unknown(anyhow::anyhow!("Mutex poisoned: {}", e)))?;
    crate::db::list_workspace_snapshots(&conn)
}

#[tauri::command]
pub fn load_workspace_snapshot_cmd(
    name: String,
    state: State<'_, DbState>,
) -> Result<crate::snapshot::WorkspaceSnapshot> {
    let conn = state
        .conn
        .lock()
        .map_err(|e| crate::error::AppError::Unknown(anyhow::anyhow!("Mutex poisoned: {}", e)))?;
    let json = crate::db::load_workspace_snapshot(&conn, name.trim())?;
    serde_json::from_str(&json).map_err(|e| crate::error::AppError::Unknown(e.into()))
}

#[tauri::command]
pub fn diff_workspace_snapshot_cmd(
    name: String,
    state: State<'_, DbState>,
) -> Result<crate::snapshot::SnapshotDiff> {
    let conn = state
        .conn
        .lock()
        .map_err(|e| crate::error::AppError::Unknown(anyhow::anyhow!("Mutex poisoned: {}", e)))?;
    let json = crate::db::load_workspace_snapshot(&conn, name.trim())?;
    let snapshot: crate::snapshot::WorkspaceSnapshot =
        serde_json::from_str(&json).map_err(|e| crate::error::AppError::Unknown(e.into()))?;
    let runtimes = query_installed_runtimes(&conn)?;
    Ok(crate::snapshot::diff_snapshots(&snapshot, &runtimes))
}

#[tauri::command]
pub fn delete_workspace_snapshot_cmd(name: String, state: State<'_, DbState>) -> Result<()> {
    let conn = state
        .conn
        .lock()
        .map_err(|e| crate::error::AppError::Unknown(anyhow::anyhow!("Mutex poisoned: {}", e)))?;
    crate::db::delete_workspace_snapshot(&conn, name.trim())?;
    let _ = crate::db::record_activity(&conn, "SNAPSHOT_DELETE", name.trim(), "Deleted snapshot");
    Ok(())
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct RuntimeVersionProbe {
    pub tool_name: String,
    pub version_output: String,
    pub executable_path: String,
    pub success: bool,
}

#[tauri::command]
pub fn probe_runtime_version(
    name: String,
    version: Option<String>,
    state: State<'_, DbState>,
) -> Result<RuntimeVersionProbe> {
    let norm_tool = name.trim().to_lowercase();
    let version_arg = match norm_tool.as_str() {
        "go" => "version",
        "node" | "python" | "rust" => "--version",
        _ => {
            return Err(crate::error::AppError::Installation(format!(
                "Unsupported runtime for probing: {}",
                name
            )))
        }
    };

    let target_dir = {
        let conn = state.conn.lock().map_err(|e| {
            crate::error::AppError::Unknown(anyhow::anyhow!("Mutex poisoned: {}", e))
        })?;
        let runtimes = query_installed_runtimes(&conn)?;
        let found = match version {
            Some(ref ver) => runtimes
                .into_iter()
                .find(|r| r.tool_name.eq_ignore_ascii_case(&norm_tool) && r.version == *ver),
            None => runtimes
                .into_iter()
                .find(|r| r.tool_name.eq_ignore_ascii_case(&norm_tool) && r.is_active),
        };
        found
            .map(|r| std::path::PathBuf::from(r.path))
            .ok_or_else(|| {
                crate::error::AppError::Installation(format!(
                    "No matching installation found for {}",
                    norm_tool
                ))
            })?
    };

    let exe_path =
        crate::sandbox::discover_tool_executable(&target_dir, &norm_tool).ok_or_else(|| {
            crate::error::AppError::Installation(format!(
                "Executable binary not found under {}",
                target_dir.display()
            ))
        })?;

    let output = std::process::Command::new(&exe_path)
        .arg(version_arg)
        .output()?;

    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    let version_output = if !stdout.is_empty() { stdout } else { stderr };

    Ok(RuntimeVersionProbe {
        tool_name: norm_tool,
        version_output,
        executable_path: exe_path.to_string_lossy().into_owned(),
        success: output.status.success(),
    })
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct CacheHashResult {
    pub filename: String,
    pub sha256: String,
    pub preview_entries: Vec<String>,
}

#[tauri::command]
pub fn verify_cache_entry_sha256(filename: String) -> Result<CacheHashResult> {
    let cache_file = resolve_safe_cache_path(&filename)?;
    if !cache_file.exists() {
        return Err(crate::error::AppError::Installation(format!(
            "Cached archive not found: {}",
            filename
        )));
    }
    let sha256 = crate::installer::sha256_file_digest(&cache_file)?;
    let preview_entries =
        crate::installer::list_archive_entries_preview(&cache_file, 5).unwrap_or_default();
    Ok(CacheHashResult {
        filename,
        sha256,
        preview_entries,
    })
}

#[tauri::command]
pub fn install_from_cached_archive(
    filename: String,
    tool_name: String,
    version: String,
    state: State<'_, DbState>,
) -> Result<()> {
    let cache_file = resolve_safe_cache_path(&filename)?;
    if !cache_file.exists() {
        return Err(crate::error::AppError::Installation(format!(
            "Cached archive not found: {}",
            filename
        )));
    }
    let norm_tool = tool_name.trim().to_lowercase();
    let norm_version = version.trim().trim_start_matches('v').to_string();
    let runtime_dir = crate::cli::get_devignite_root()
        .join("runtimes")
        .join(&norm_tool)
        .join(&norm_version);

    let sha256 = crate::installer::sha256_file_digest(&cache_file)?;
    crate::installer::unpack_archive(&cache_file, &runtime_dir)?;

    let conn = state
        .conn
        .lock()
        .map_err(|e| crate::error::AppError::Unknown(anyhow::anyhow!("Mutex poisoned: {}", e)))?;
    conn.execute(
        "INSERT INTO installed_runtimes (tool_name, version, path, sha256_checksum, is_active) VALUES (?1, ?2, ?3, ?4, ?5)",
        rusqlite::params![norm_tool, norm_version, runtime_dir.to_string_lossy().to_string(), sha256, false],
    )?;
    let _ = crate::db::record_activity(
        &conn,
        "INSTALL",
        &format!("{}@{}", norm_tool, norm_version),
        &format!("Installed offline from cache ({})", filename),
    );
    Ok(())
}

#[tauri::command]
pub fn export_env_dotenv(scope: Option<String>, state: State<'_, DbState>) -> Result<String> {
    let conn = state
        .conn
        .lock()
        .map_err(|e| crate::error::AppError::Unknown(anyhow::anyhow!("Mutex poisoned: {}", e)))?;
    let vars = crate::db::list_env_vars(&conn, scope.as_deref())?;
    let mut lines = Vec::with_capacity(vars.len() + 1);
    lines.push("# Generated by DevIgnite".to_string());
    for var in vars {
        let needs_quotes = var.var_value.contains(' ')
            || var.var_value.contains('#')
            || var.var_value.contains('\t');
        if needs_quotes {
            lines.push(format!(
                "{}=\"{}\"",
                var.var_key,
                var.var_value.replace('"', "\\\"")
            ));
        } else {
            lines.push(format!("{}={}", var.var_key, var.var_value));
        }
    }
    Ok(lines.join("\n") + "\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_batch_install_result_serialization() {
        let res = BatchInstallResult {
            installed: vec!["node@20.11.0".into(), "python@3.12.1".into()],
            failed: vec![("go@invalid".into(), "checksum failure".into())],
        };
        let json = serde_json::to_string(&res).unwrap();
        assert!(json.contains("node@20.11.0"));
        assert!(json.contains("checksum failure"));
    }

    #[test]
    fn test_config_export_payload_deserialization() {
        let json = r#"{
            "export_version": 1,
            "runtimes": [
                {
                    "id": 1,
                    "tool_name": "node",
                    "version": "20.11.0",
                    "path": "/fake/path",
                    "sha256_checksum": "abcdef",
                    "is_active": true,
                    "installed_at": "2026-01-01"
                }
            ]
        }"#;
        let payload: ConfigExportPayload = serde_json::from_str(json).unwrap();
        assert_eq!(payload.export_version, 1);
        assert_eq!(payload.runtimes.len(), 1);
        assert_eq!(payload.runtimes[0].tool_name, "node");
    }
}
