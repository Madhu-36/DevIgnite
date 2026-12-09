pub mod cli;
pub mod commands;
pub mod config;
pub mod db;
pub mod doctor;
pub mod error;
pub mod installer;
pub mod sandbox;
pub mod snapshot;
pub mod tray;

use db::DbState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let devignite_dir = cli::get_devignite_root();

    let db_path = devignite_dir.join("devignite.db");

    let db_conn = db::init_db(db_path).expect("Failed to initialize database");

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(DbState {
            conn: std::sync::Mutex::new(db_conn),
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_installed_runtimes,
            commands::install_runtime,
            commands::switch_version,
            commands::uninstall_runtime,
            commands::get_system_config,
            commands::set_system_config,
            commands::clear_cache,
            commands::run_diagnostics_cmd,
            commands::auto_fix_diagnostics_cmd,
            commands::get_system_path_status,
            commands::export_runtimes_config,
            commands::list_available_remote_versions,
            commands::get_disk_usage_stats,
            commands::get_switch_history,
            commands::optimize_database,
            commands::get_project_env_config,
            commands::generate_project_rc,
            commands::get_runtime_aliases,
            commands::sync_aliases,
            commands::test_network_connection,
            commands::install_runtimes_batch,
            commands::import_runtimes_config,
            commands::get_security_audit_report,
            commands::verify_runtime_integrity,
            commands::get_env_vars,
            commands::set_env_var,
            commands::delete_env_var,
            commands::pin_runtime_version,
            commands::unpin_runtime_version,
            commands::get_pinned_versions,
            commands::get_activity_logs,
            commands::get_shell_init_script,
            commands::export_diagnostics_report,
            commands::list_cache_entries,
            commands::delete_cache_entry,
            commands::import_tool_versions,
            commands::export_tool_versions_cmd,
            commands::get_system_info,
            commands::save_workspace_snapshot_cmd,
            commands::list_workspace_snapshots_cmd,
            commands::load_workspace_snapshot_cmd,
            commands::diff_workspace_snapshot_cmd,
            commands::delete_workspace_snapshot_cmd,
            commands::probe_runtime_version,
            commands::verify_cache_entry_sha256,
            commands::install_from_cached_archive,
            commands::export_env_dotenv
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
