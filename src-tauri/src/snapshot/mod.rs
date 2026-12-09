use crate::db::{Runtime, SandboxEnvVar};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RuntimeLockEntry {
    pub tool_name: String,
    pub version: String,
    pub sha256_checksum: String,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WorkspaceSnapshot {
    pub schema_version: u32,
    pub os: String,
    pub arch: String,
    pub runtimes: Vec<RuntimeLockEntry>,
    pub env_vars: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SnapshotDiffItem {
    pub tool_name: String,
    pub snapshot_version: Option<String>,
    pub current_version: Option<String>,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SnapshotDiff {
    pub is_in_sync: bool,
    pub changes: Vec<SnapshotDiffItem>,
}

pub fn build_snapshot(
    runtimes: &[Runtime],
    global_env_vars: &[SandboxEnvVar],
) -> WorkspaceSnapshot {
    let mut locked: Vec<RuntimeLockEntry> = runtimes
        .iter()
        .filter(|rt| rt.is_active)
        .map(|rt| RuntimeLockEntry {
            tool_name: rt.tool_name.clone(),
            version: rt.version.clone(),
            sha256_checksum: rt.sha256_checksum.clone(),
            is_active: rt.is_active,
        })
        .collect();
    locked.sort_by(|a, b| a.tool_name.cmp(&b.tool_name));

    let mut env_vars = BTreeMap::new();
    for var in global_env_vars {
        env_vars.insert(var.var_key.clone(), var.var_value.clone());
    }

    WorkspaceSnapshot {
        schema_version: 1,
        os: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
        runtimes: locked,
        env_vars,
    }
}

pub fn diff_snapshots(snapshot: &WorkspaceSnapshot, current_runtimes: &[Runtime]) -> SnapshotDiff {
    let mut snap_map: HashMap<String, String> = HashMap::new();
    for entry in &snapshot.runtimes {
        snap_map.insert(entry.tool_name.to_lowercase(), entry.version.clone());
    }

    let mut curr_map: HashMap<String, String> = HashMap::new();
    for rt in current_runtimes {
        if rt.is_active {
            curr_map.insert(rt.tool_name.to_lowercase(), rt.version.clone());
        }
    }

    let mut all_tools: Vec<String> = snap_map.keys().chain(curr_map.keys()).cloned().collect();
    all_tools.sort();
    all_tools.dedup();

    let mut changes = Vec::new();
    let mut is_in_sync = true;

    for tool in all_tools {
        let snap_ver = snap_map.get(&tool).cloned();
        let curr_ver = curr_map.get(&tool).cloned();
        let status = match (&snap_ver, &curr_ver) {
            (Some(sv), Some(cv)) if sv == cv => "matched".to_string(),
            (Some(_), Some(_)) => {
                is_in_sync = false;
                "version_mismatch".to_string()
            }
            (Some(_), None) => {
                is_in_sync = false;
                "missing_locally".to_string()
            }
            (None, Some(_)) => {
                is_in_sync = false;
                "extra_locally".to_string()
            }
            (None, None) => continue,
        };

        changes.push(SnapshotDiffItem {
            tool_name: tool,
            snapshot_version: snap_ver,
            current_version: curr_ver,
            status,
        });
    }

    SnapshotDiff {
        is_in_sync,
        changes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mock_runtime(tool: &str, ver: &str, active: bool) -> Runtime {
        Runtime {
            id: 1,
            tool_name: tool.to_string(),
            version: ver.to_string(),
            path: "/tmp".to_string(),
            sha256_checksum: "abc".to_string(),
            is_active: active,
            installed_at: "2026-01-01".to_string(),
        }
    }

    #[test]
    fn test_build_snapshot_captures_active_only() {
        let runtimes = vec![
            mock_runtime("node", "20.11.0", true),
            mock_runtime("node", "18.19.0", false),
            mock_runtime("python", "3.12.1", true),
        ];
        let snap = build_snapshot(&runtimes, &[]);
        assert_eq!(snap.runtimes.len(), 2);
        assert_eq!(snap.runtimes[0].tool_name, "node");
        assert_eq!(snap.runtimes[1].tool_name, "python");
    }

    #[test]
    fn test_snapshot_diff_detects_all_drift_states() {
        let base_runtimes = vec![
            mock_runtime("node", "20.11.0", true),
            mock_runtime("python", "3.12.1", true),
            mock_runtime("go", "1.22.0", true),
        ];
        let env = vec![SandboxEnvVar {
            id: 1,
            scope: "global".into(),
            var_key: "DEVIGNITE_ENV".into(),
            var_value: "ci".into(),
            updated_at: "2026-01-01".into(),
        }];
        let snap = build_snapshot(&base_runtimes, &env);
        assert_eq!(snap.env_vars.get("DEVIGNITE_ENV").unwrap(), "ci");

        let current_runtimes = vec![
            mock_runtime("node", "20.11.0", true),  // matched
            mock_runtime("python", "3.11.8", true), // mismatch
            mock_runtime("rust", "1.76.0", true),   // extra locally; go missing
        ];

        let diff = diff_snapshots(&snap, &current_runtimes);
        assert!(!diff.is_in_sync);
        assert_eq!(diff.changes.len(), 4);

        let go_item = diff.changes.iter().find(|c| c.tool_name == "go").unwrap();
        assert_eq!(go_item.status, "missing_locally");

        let rust_item = diff.changes.iter().find(|c| c.tool_name == "rust").unwrap();
        assert_eq!(rust_item.status, "extra_locally");

        let node_item = diff.changes.iter().find(|c| c.tool_name == "node").unwrap();
        assert_eq!(node_item.status, "matched");

        let py_item = diff
            .changes
            .iter()
            .find(|c| c.tool_name == "python")
            .unwrap();
        assert_eq!(py_item.status, "version_mismatch");
    }

    #[test]
    fn test_snapshot_json_roundtrip() {
        let runtimes = vec![mock_runtime("node", "20.11.0", true)];
        let snap = build_snapshot(&runtimes, &[]);
        let json = serde_json::to_string(&snap).unwrap();
        let decoded: WorkspaceSnapshot = serde_json::from_str(&json).unwrap();
        assert_eq!(snap, decoded);
    }
}
