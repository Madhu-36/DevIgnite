use crate::commands::query_installed_runtimes;
use crate::db;
use crate::doctor;
use crate::error::{AppError, Result};
use crate::sandbox;
use crate::snapshot;
use std::path::PathBuf;

#[derive(Debug, PartialEq, Eq)]
pub enum CliCommand {
    Help,
    Version,
    List,
    Use { tool: String, version: String },
    Pin { tool: String, version: String },
    Env { scope: Option<String> },
    ExportEnv { scope: Option<String> },
    Snapshot { name: String },
    CacheClear,
    Doctor,
    RunGui,
}

pub fn parse_cli_args(args: &[String]) -> CliCommand {
    if args.len() <= 1 {
        return CliCommand::RunGui;
    }

    match args[1].as_str() {
        "--help" | "-h" | "help" => CliCommand::Help,
        "--version" | "-v" | "version" => CliCommand::Version,
        "list" | "ls" => CliCommand::List,
        "use" => {
            if args.len() >= 4 {
                CliCommand::Use {
                    tool: args[2].to_lowercase(),
                    version: args[3].clone(),
                }
            } else {
                CliCommand::Help
            }
        }
        "pin" => {
            if args.len() >= 4 {
                CliCommand::Pin {
                    tool: args[2].to_lowercase(),
                    version: args[3].clone(),
                }
            } else {
                CliCommand::Help
            }
        }
        "env" => CliCommand::Env {
            scope: args.get(2).map(|s| s.to_lowercase()),
        },
        "export-env" => CliCommand::ExportEnv {
            scope: args.get(2).map(|s| s.to_lowercase()),
        },
        "snapshot" => {
            if args.len() >= 3 {
                CliCommand::Snapshot {
                    name: args[2].clone(),
                }
            } else {
                CliCommand::Help
            }
        }
        "cache-clear" => CliCommand::CacheClear,
        "doctor" | "diagnose" => CliCommand::Doctor,
        _ => CliCommand::RunGui,
    }
}

pub fn get_devignite_root() -> PathBuf {
    if let Ok(custom_root) = std::env::var("DEVIGNITE_ROOT") {
        if !custom_root.trim().is_empty() {
            return PathBuf::from(custom_root);
        }
    }

    directories::UserDirs::new()
        .map(|dirs| dirs.home_dir().join(".devignite"))
        .unwrap_or_else(|| PathBuf::from(".devignite"))
}

pub fn print_help() {
    println!(
        r#"DevIgnite - High-Performance Sandboxed Developer Environment Manager

USAGE:
    devignite [COMMAND] [OPTIONS]

COMMANDS:
    list, ls                    List all installed runtimes
    use <tool> <version>        Switch active runtime symlink
    pin <tool> <version>        Pin default version for a runtime
    env [scope]                 List sandboxed environment variables
    export-env [scope]          Print .env exports for sandboxed variables
    snapshot <name>             Capture active workspace snapshot in SQLite
    cache-clear                 Flush cached runtime download archives
    doctor, diagnose            Run integrity checks and diagnostics
    version, -v, --version      Display DevIgnite version
    help, -h, --help            Print help information

ENVIRONMENT:
    DEVIGNITE_ROOT              Custom directory for ~/.devignite storage
"#
    );
}

pub fn execute_list() -> Result<()> {
    let root = get_devignite_root();
    let conn = db::init_db(root.join("devignite.db"))?;
    let mut stmt = conn.prepare(
        "SELECT tool_name, version, path, is_active FROM installed_runtimes ORDER BY tool_name, version",
    )?;

    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, bool>(3)?,
        ))
    })?;

    println!("Installed Runtimes:");
    let mut count = 0;
    for entry in rows.flatten() {
        let marker = if entry.3 { "*" } else { " " };
        println!("  {} {:<8} v{:<10} ({})", marker, entry.0, entry.1, entry.2);
        count += 1;
    }

    if count == 0 {
        println!("  (none installed)");
    }

    Ok(())
}

pub fn execute_use(tool: &str, version: &str) -> Result<()> {
    let root = get_devignite_root();
    let bin_dir = root.join("bin");
    let runtime_dir = root.join("runtimes").join(tool).join(version);

    if !runtime_dir.exists() {
        return Err(AppError::Installation(format!(
            "Runtime {} v{} not found at {}",
            tool,
            version,
            runtime_dir.display()
        )));
    }

    let symlink_path = bin_dir.join(tool);
    sandbox::create_symlink(&runtime_dir, &symlink_path)?;
    sandbox::broadcast_path_change(&bin_dir)?;

    let conn = db::init_db(root.join("devignite.db"))?;
    conn.execute(
        "UPDATE installed_runtimes SET is_active = 0 WHERE tool_name = ?1",
        rusqlite::params![tool],
    )?;
    conn.execute(
        "UPDATE installed_runtimes SET is_active = 1 WHERE tool_name = ?1 AND version = ?2",
        rusqlite::params![tool, version],
    )?;
    let _ = db::log_switch(&conn, tool, version);

    println!(
        "[OK] Switched {} symlink to v{} ({})",
        tool,
        version,
        runtime_dir.display()
    );
    Ok(())
}

pub fn execute_doctor() -> Result<()> {
    let root = get_devignite_root();
    let report = doctor::run_diagnostics(&root.join("bin"))?;

    println!("DevIgnite Doctor Diagnostics:");
    println!(
        "  Symlink Integrity : {}",
        if report.symlink_healthy {
            "OK"
        } else {
            "FAILED"
        }
    );
    println!(
        "  PATH Registration : {}",
        if report.devignite_in_path {
            "OK"
        } else {
            "MISSING"
        }
    );
    println!(
        "  Write Permissions : {}",
        if report.permissions_ok {
            "OK"
        } else {
            "DENIED"
        }
    );
    println!(
        "  Overall Health    : {}",
        if report.is_healthy {
            "Healthy"
        } else {
            "Needs Attention"
        }
    );

    for detail in report.error_details {
        println!("  [WARN] {}", detail);
    }

    Ok(())
}

pub fn execute_pin(tool: &str, version: &str) -> Result<()> {
    let root = get_devignite_root();
    let conn = db::init_db(root.join("devignite.db"))?;
    db::pin_version(&conn, tool, version)?;
    let _ = db::record_activity(
        &conn,
        "PIN",
        &format!("{}@{}", tool, version),
        "Pinned via CLI",
    );
    println!("[OK] Pinned {} to v{}", tool, version);
    Ok(())
}

pub fn execute_env(scope: Option<&str>) -> Result<()> {
    let root = get_devignite_root();
    let conn = db::init_db(root.join("devignite.db"))?;
    let vars = db::list_env_vars(&conn, scope)?;
    if vars.is_empty() {
        println!("No sandboxed environment variables configured.");
    } else {
        for v in vars {
            println!("[{}] {}={}", v.scope, v.var_key, v.var_value);
        }
    }
    Ok(())
}

pub fn execute_cache_clear() -> Result<()> {
    let cache_dir = get_devignite_root().join("cache");
    if cache_dir.exists() {
        std::fs::remove_dir_all(&cache_dir)?;
        std::fs::create_dir_all(&cache_dir)?;
    }
    println!("[OK] Cleared archive cache at {}", cache_dir.display());
    Ok(())
}

pub fn execute_export_env(scope: Option<&str>) -> Result<()> {
    let root = get_devignite_root();
    let conn = db::init_db(root.join("devignite.db"))?;
    let vars = db::list_env_vars(&conn, scope)?;
    for v in vars {
        println!("{}={}", v.var_key, v.var_value);
    }
    Ok(())
}

pub fn execute_snapshot(name: &str) -> Result<()> {
    let root = get_devignite_root();
    let conn = db::init_db(root.join("devignite.db"))?;
    let runtimes = query_installed_runtimes(&conn)?;
    let env_vars = db::list_env_vars(&conn, Some("global"))?;
    let snap = snapshot::build_snapshot(&runtimes, &env_vars);
    let json = serde_json::to_string_pretty(&snap).map_err(|e| AppError::Unknown(e.into()))?;
    db::save_workspace_snapshot(&conn, name, &json, snap.runtimes.len() as i64)?;
    println!(
        "[OK] Saved workspace snapshot '{}' ({} active runtimes)",
        name,
        snap.runtimes.len()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_cli_args_help() {
        let args = vec!["devignite".into(), "--help".into()];
        assert_eq!(parse_cli_args(&args), CliCommand::Help);

        let args_short = vec!["devignite".into(), "-h".into()];
        assert_eq!(parse_cli_args(&args_short), CliCommand::Help);
    }

    #[test]
    fn test_parse_cli_args_list() {
        let args = vec!["devignite".into(), "list".into()];
        assert_eq!(parse_cli_args(&args), CliCommand::List);

        let args_ls = vec!["devignite".into(), "ls".into()];
        assert_eq!(parse_cli_args(&args_ls), CliCommand::List);
    }

    #[test]
    fn test_parse_cli_args_use() {
        let args = vec![
            "devignite".into(),
            "use".into(),
            "Node".into(),
            "20.11.0".into(),
        ];
        assert_eq!(
            parse_cli_args(&args),
            CliCommand::Use {
                tool: "node".into(),
                version: "20.11.0".into(),
            }
        );
    }

    #[test]
    fn test_parse_cli_args_empty_runs_gui() {
        let args = vec!["devignite".into()];
        assert_eq!(parse_cli_args(&args), CliCommand::RunGui);
    }

    #[test]
    fn test_get_devignite_root_default() {
        let root = get_devignite_root();
        assert!(root.to_string_lossy().contains(".devignite"));
    }

    #[test]
    fn test_parse_cli_args_extended_commands() {
        let pin_args = vec![
            "devignite".into(),
            "pin".into(),
            "Python".into(),
            "3.12.1".into(),
        ];
        assert_eq!(
            parse_cli_args(&pin_args),
            CliCommand::Pin {
                tool: "python".into(),
                version: "3.12.1".into()
            }
        );

        let env_args = vec!["devignite".into(), "env".into(), "NODE".into()];
        assert_eq!(
            parse_cli_args(&env_args),
            CliCommand::Env {
                scope: Some("node".into())
            }
        );

        let cache_args = vec!["devignite".into(), "cache-clear".into()];
        assert_eq!(parse_cli_args(&cache_args), CliCommand::CacheClear);

        let snap_args = vec!["devignite".into(), "snapshot".into(), "ci-v1".into()];
        assert_eq!(
            parse_cli_args(&snap_args),
            CliCommand::Snapshot {
                name: "ci-v1".into()
            }
        );

        let export_args = vec!["devignite".into(), "export-env".into(), "GLOBAL".into()];
        assert_eq!(
            parse_cli_args(&export_args),
            CliCommand::ExportEnv {
                scope: Some("global".into())
            }
        );
    }
}
