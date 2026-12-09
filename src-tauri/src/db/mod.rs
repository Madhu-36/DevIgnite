use crate::error::Result;
use rusqlite::Connection;
use std::path::PathBuf;

pub struct DbState {
    pub conn: std::sync::Mutex<Connection>,
}

#[derive(Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct Runtime {
    pub id: i64,
    pub tool_name: String,
    pub version: String,
    pub path: String,
    pub sha256_checksum: String,
    pub is_active: bool,
    pub installed_at: String,
}

#[derive(Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct SwitchHistoryEntry {
    pub id: i64,
    pub tool_name: String,
    pub version: String,
    pub switched_at: String,
}

#[derive(Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct DiskUsageStats {
    pub runtimes_bytes: u64,
    pub cache_bytes: u64,
    pub db_bytes: u64,
    pub total_bytes: u64,
}

#[derive(Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct SandboxEnvVar {
    pub id: i64,
    pub scope: String,
    pub var_key: String,
    pub var_value: String,
    pub updated_at: String,
}

#[derive(Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct RuntimePin {
    pub tool_name: String,
    pub version: String,
    pub pinned_at: String,
}

#[derive(Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct ActivityLogEntry {
    pub id: i64,
    pub action: String,
    pub target: String,
    pub details: String,
    pub created_at: String,
}

#[derive(Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct SavedSnapshotSummary {
    pub id: i64,
    pub name: String,
    pub runtime_count: i64,
    pub created_at: String,
}

pub fn calculate_dir_size(path: &std::path::Path) -> u64 {
    let mut total = 0;
    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {
            if let Ok(meta) = entry.metadata() {
                if meta.is_dir() {
                    total += calculate_dir_size(&entry.path());
                } else {
                    total += meta.len();
                }
            }
        }
    }
    total
}

pub fn get_disk_usage(root: &std::path::Path) -> DiskUsageStats {
    let runtimes_bytes = calculate_dir_size(&root.join("runtimes"));
    let cache_bytes = calculate_dir_size(&root.join("cache"));
    let db_bytes = std::fs::metadata(root.join("devignite.db"))
        .map(|m| m.len())
        .unwrap_or(0);

    DiskUsageStats {
        runtimes_bytes,
        cache_bytes,
        db_bytes,
        total_bytes: runtimes_bytes + cache_bytes + db_bytes,
    }
}

pub fn run_migrations(conn: &Connection) -> Result<()> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY,
            applied_at DATETIME DEFAULT CURRENT_TIMESTAMP
        )",
        [],
    )?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS installed_runtimes (
            id INTEGER PRIMARY KEY,
            tool_name TEXT NOT NULL,
            version TEXT NOT NULL,
            path TEXT NOT NULL,
            sha256_checksum TEXT NOT NULL,
            is_active BOOLEAN NOT NULL DEFAULT 0,
            installed_at DATETIME DEFAULT CURRENT_TIMESTAMP
        )",
        [],
    )?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS system_config (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        )",
        [],
    )?;

    // Create index on tool_name and version for fast query lookups
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_runtimes_tool_version ON installed_runtimes(tool_name, version)",
        [],
    )?;

    // Mark migration v1 as applied
    conn.execute(
        "INSERT OR IGNORE INTO schema_migrations (version) VALUES (1)",
        [],
    )?;

    // Migration v2: runtime_switch_history
    conn.execute(
        "CREATE TABLE IF NOT EXISTS runtime_switch_history (
            id INTEGER PRIMARY KEY,
            tool_name TEXT NOT NULL,
            version TEXT NOT NULL,
            switched_at DATETIME DEFAULT CURRENT_TIMESTAMP
        )",
        [],
    )?;

    conn.execute(
        "INSERT OR IGNORE INTO schema_migrations (version) VALUES (2)",
        [],
    )?;

    // Migration v3: sandbox_env_vars
    conn.execute(
        "CREATE TABLE IF NOT EXISTS sandbox_env_vars (
            id INTEGER PRIMARY KEY,
            scope TEXT NOT NULL DEFAULT 'global',
            var_key TEXT NOT NULL,
            var_value TEXT NOT NULL,
            updated_at DATETIME DEFAULT CURRENT_TIMESTAMP,
            UNIQUE(scope, var_key)
        )",
        [],
    )?;

    conn.execute(
        "INSERT OR IGNORE INTO schema_migrations (version) VALUES (3)",
        [],
    )?;

    // Migration v4: runtime_pins & activity_logs
    conn.execute(
        "CREATE TABLE IF NOT EXISTS runtime_pins (
            tool_name TEXT PRIMARY KEY,
            version TEXT NOT NULL,
            pinned_at DATETIME DEFAULT CURRENT_TIMESTAMP
        )",
        [],
    )?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS activity_logs (
            id INTEGER PRIMARY KEY,
            action TEXT NOT NULL,
            target TEXT NOT NULL,
            details TEXT NOT NULL DEFAULT '',
            created_at DATETIME DEFAULT CURRENT_TIMESTAMP
        )",
        [],
    )?;

    conn.execute(
        "INSERT OR IGNORE INTO schema_migrations (version) VALUES (4)",
        [],
    )?;

    // Migration v5: workspace_snapshots
    conn.execute(
        "CREATE TABLE IF NOT EXISTS workspace_snapshots (
            id INTEGER PRIMARY KEY,
            name TEXT NOT NULL UNIQUE,
            snapshot_json TEXT NOT NULL,
            runtime_count INTEGER NOT NULL DEFAULT 0,
            created_at DATETIME DEFAULT CURRENT_TIMESTAMP
        )",
        [],
    )?;

    conn.execute(
        "INSERT OR IGNORE INTO schema_migrations (version) VALUES (5)",
        [],
    )?;

    Ok(())
}

pub fn save_workspace_snapshot(
    conn: &Connection,
    name: &str,
    snapshot_json: &str,
    runtime_count: i64,
) -> Result<()> {
    conn.execute(
        "INSERT INTO workspace_snapshots (name, snapshot_json, runtime_count, created_at)
         VALUES (?1, ?2, ?3, CURRENT_TIMESTAMP)
         ON CONFLICT(name) DO UPDATE SET
         snapshot_json = excluded.snapshot_json,
         runtime_count = excluded.runtime_count,
         created_at = CURRENT_TIMESTAMP",
        rusqlite::params![name, snapshot_json, runtime_count],
    )?;
    Ok(())
}

pub fn list_workspace_snapshots(conn: &Connection) -> Result<Vec<SavedSnapshotSummary>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, runtime_count, created_at FROM workspace_snapshots ORDER BY id DESC",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(SavedSnapshotSummary {
            id: row.get(0)?,
            name: row.get(1)?,
            runtime_count: row.get(2)?,
            created_at: row.get(3)?,
        })
    })?;
    Ok(rows.flatten().collect())
}

pub fn load_workspace_snapshot(conn: &Connection, name: &str) -> Result<String> {
    let mut stmt = conn.prepare("SELECT snapshot_json FROM workspace_snapshots WHERE name = ?1")?;
    let json: String = stmt.query_row(rusqlite::params![name], |row| row.get(0))?;
    Ok(json)
}

pub fn delete_workspace_snapshot(conn: &Connection, name: &str) -> Result<()> {
    conn.execute(
        "DELETE FROM workspace_snapshots WHERE name = ?1",
        rusqlite::params![name],
    )?;
    Ok(())
}

pub fn pin_version(conn: &Connection, tool: &str, version: &str) -> Result<()> {
    conn.execute(
        "INSERT INTO runtime_pins (tool_name, version, pinned_at)
         VALUES (?1, ?2, CURRENT_TIMESTAMP)
         ON CONFLICT(tool_name) DO UPDATE SET
         version = excluded.version,
         pinned_at = CURRENT_TIMESTAMP",
        rusqlite::params![tool, version],
    )?;
    Ok(())
}

pub fn unpin_version(conn: &Connection, tool: &str) -> Result<()> {
    conn.execute(
        "DELETE FROM runtime_pins WHERE tool_name = ?1",
        rusqlite::params![tool],
    )?;
    Ok(())
}

pub fn list_pinned_versions(conn: &Connection) -> Result<Vec<RuntimePin>> {
    let mut stmt =
        conn.prepare("SELECT tool_name, version, pinned_at FROM runtime_pins ORDER BY tool_name")?;
    let rows = stmt.query_map([], |row| {
        Ok(RuntimePin {
            tool_name: row.get(0)?,
            version: row.get(1)?,
            pinned_at: row.get(2)?,
        })
    })?;
    Ok(rows.flatten().collect())
}

pub fn record_activity(conn: &Connection, action: &str, target: &str, details: &str) -> Result<()> {
    conn.execute(
        "INSERT INTO activity_logs (action, target, details) VALUES (?1, ?2, ?3)",
        rusqlite::params![action, target, details],
    )?;
    Ok(())
}

pub fn list_activity_logs(conn: &Connection, limit: i64) -> Result<Vec<ActivityLogEntry>> {
    let mut stmt = conn.prepare(
        "SELECT id, action, target, details, created_at FROM activity_logs ORDER BY id DESC LIMIT ?1",
    )?;
    let rows = stmt.query_map(rusqlite::params![limit], |row| {
        Ok(ActivityLogEntry {
            id: row.get(0)?,
            action: row.get(1)?,
            target: row.get(2)?,
            details: row.get(3)?,
            created_at: row.get(4)?,
        })
    })?;
    Ok(rows.flatten().collect())
}

pub fn list_env_vars(conn: &Connection, scope: Option<&str>) -> Result<Vec<SandboxEnvVar>> {
    let mut vars = Vec::new();
    match scope {
        Some(s) => {
            let mut stmt = conn.prepare(
                "SELECT id, scope, var_key, var_value, updated_at FROM sandbox_env_vars WHERE scope = ?1 ORDER BY var_key",
            )?;
            let rows = stmt.query_map(rusqlite::params![s], |row| {
                Ok(SandboxEnvVar {
                    id: row.get(0)?,
                    scope: row.get(1)?,
                    var_key: row.get(2)?,
                    var_value: row.get(3)?,
                    updated_at: row.get(4)?,
                })
            })?;
            for item in rows.flatten() {
                vars.push(item);
            }
        }
        None => {
            let mut stmt = conn.prepare(
                "SELECT id, scope, var_key, var_value, updated_at FROM sandbox_env_vars ORDER BY scope, var_key",
            )?;
            let rows = stmt.query_map([], |row| {
                Ok(SandboxEnvVar {
                    id: row.get(0)?,
                    scope: row.get(1)?,
                    var_key: row.get(2)?,
                    var_value: row.get(3)?,
                    updated_at: row.get(4)?,
                })
            })?;
            for item in rows.flatten() {
                vars.push(item);
            }
        }
    }
    Ok(vars)
}

pub fn upsert_env_var(conn: &Connection, scope: &str, key: &str, value: &str) -> Result<()> {
    conn.execute(
        "INSERT INTO sandbox_env_vars (scope, var_key, var_value, updated_at)
         VALUES (?1, ?2, ?3, CURRENT_TIMESTAMP)
         ON CONFLICT(scope, var_key) DO UPDATE SET
         var_value = excluded.var_value,
         updated_at = CURRENT_TIMESTAMP",
        rusqlite::params![scope, key, value],
    )?;
    Ok(())
}

pub fn remove_env_var(conn: &Connection, scope: &str, key: &str) -> Result<()> {
    conn.execute(
        "DELETE FROM sandbox_env_vars WHERE scope = ?1 AND var_key = ?2",
        rusqlite::params![scope, key],
    )?;
    Ok(())
}

pub fn log_switch(conn: &Connection, tool: &str, version: &str) -> Result<()> {
    conn.execute(
        "INSERT INTO runtime_switch_history (tool_name, version) VALUES (?1, ?2)",
        rusqlite::params![tool, version],
    )?;
    Ok(())
}

pub fn init_db(db_path: PathBuf) -> Result<Connection> {
    if let Some(parent) = db_path.parent() {
        if !parent.exists() {
            std::fs::create_dir_all(parent)?;
        }
    }

    let conn = Connection::open(db_path)?;
    run_migrations(&conn)?;

    Ok(conn)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_in_memory_db_migrations() {
        let conn = Connection::open_in_memory().unwrap();
        run_migrations(&conn).unwrap();

        let count: i64 = conn
            .query_row("SELECT count(*) FROM schema_migrations", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(count, 5);
    }

    #[test]
    fn test_workspace_snapshots_crud() {
        let conn = Connection::open_in_memory().unwrap();
        run_migrations(&conn).unwrap();

        save_workspace_snapshot(&conn, "baseline", "{\"schema_version\":1}", 2).unwrap();
        let list = list_workspace_snapshots(&conn).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, "baseline");
        assert_eq!(list[0].runtime_count, 2);

        let loaded = load_workspace_snapshot(&conn, "baseline").unwrap();
        assert!(loaded.contains("schema_version"));

        delete_workspace_snapshot(&conn, "baseline").unwrap();
        assert!(list_workspace_snapshots(&conn).unwrap().is_empty());
    }

    #[test]
    fn test_runtime_pins_and_activity_logs() {
        let conn = Connection::open_in_memory().unwrap();
        run_migrations(&conn).unwrap();

        pin_version(&conn, "node", "20.11.0").unwrap();
        let pins = list_pinned_versions(&conn).unwrap();
        assert_eq!(pins.len(), 1);
        assert_eq!(pins[0].version, "20.11.0");

        unpin_version(&conn, "node").unwrap();
        assert!(list_pinned_versions(&conn).unwrap().is_empty());

        record_activity(&conn, "INSTALL", "node@20.11.0", "SHA-256 verified").unwrap();
        let logs = list_activity_logs(&conn, 10).unwrap();
        assert_eq!(logs.len(), 1);
        assert_eq!(logs[0].action, "INSTALL");
    }

    #[test]
    fn test_sandbox_env_vars_crud() {
        let conn = Connection::open_in_memory().unwrap();
        run_migrations(&conn).unwrap();

        upsert_env_var(&conn, "node", "NODE_ENV", "development").unwrap();
        upsert_env_var(&conn, "global", "DEVIGNITE_SANDBOX", "1").unwrap();

        let node_vars = list_env_vars(&conn, Some("node")).unwrap();
        assert_eq!(node_vars.len(), 1);
        assert_eq!(node_vars[0].var_value, "development");

        upsert_env_var(&conn, "node", "NODE_ENV", "production").unwrap();
        let updated = list_env_vars(&conn, Some("node")).unwrap();
        assert_eq!(updated[0].var_value, "production");

        remove_env_var(&conn, "node", "NODE_ENV").unwrap();
        let after_delete = list_env_vars(&conn, Some("node")).unwrap();
        assert!(after_delete.is_empty());
    }

    #[test]
    fn test_log_switch_history() {
        let conn = Connection::open_in_memory().unwrap();
        run_migrations(&conn).unwrap();

        log_switch(&conn, "node", "20.11.0").unwrap();
        log_switch(&conn, "python", "3.12.1").unwrap();

        let count: i64 = conn
            .query_row("SELECT count(*) FROM runtime_switch_history", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(count, 2);
    }

    #[test]
    fn test_disk_usage_calculation_temp_dir() {
        let temp_dir = std::env::temp_dir().join("devignite_test_usage");
        let _ = std::fs::create_dir_all(temp_dir.join("runtimes"));
        let _ = std::fs::write(temp_dir.join("runtimes").join("dummy.bin"), b"12345678");

        let stats = get_disk_usage(&temp_dir);
        assert!(stats.runtimes_bytes >= 8);

        let _ = std::fs::remove_dir_all(temp_dir);
    }

    #[test]
    fn test_system_config_insert_and_update() {
        let conn = Connection::open_in_memory().unwrap();
        run_migrations(&conn).unwrap();

        conn.execute(
            "INSERT INTO system_config (key, value) VALUES (?1, ?2)",
            rusqlite::params!["theme", "dark"],
        )
        .unwrap();

        let val: String = conn
            .query_row(
                "SELECT value FROM system_config WHERE key = ?1",
                rusqlite::params!["theme"],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(val, "dark");
    }

    #[test]
    fn test_installed_runtime_lifecycle() {
        let conn = Connection::open_in_memory().unwrap();
        run_migrations(&conn).unwrap();

        conn.execute(
            "INSERT INTO installed_runtimes (tool_name, version, path, sha256_checksum, is_active) 
             VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params!["node", "20.11.0", "/dummy/path", "fakehash", true],
        )
        .unwrap();

        let active: bool = conn
            .query_row(
                "SELECT is_active FROM installed_runtimes WHERE tool_name = 'node' AND version = '20.11.0'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert!(active);
    }
}
