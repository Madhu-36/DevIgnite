# Workspace Snapshots & Drift Detection

DevIgnite v0.6.0 introduces reproducible **Workspace Snapshots**, allowing you to capture a portable lockfile of every installed runtime (including its SHA-256 checksum and active symlink state) alongside scoped environment variables (`global`).

---

## 1. Snapshot Payload Structure

Snapshots are persisted in SQLite (`workspace_snapshots`, migration v5) and can be copied or exported as JSON via the desktop **Snapshots** modal or headless CLI:

```json
{
  "schema_version": 1,
  "os": "windows",
  "arch": "x86_64",
  "runtimes": [
    {
      "tool_name": "node",
      "version": "20.11.0",
      "sha256_checksum": "...",
      "is_active": true
    }
  ],
  "env_vars": {
    "NODE_ENV": "development"
  }
}
```

---

## 2. Drift Detection States

When comparing a saved snapshot against the local database using `diff_workspace_snapshot_cmd`, DevIgnite produces a `SnapshotDiff` report containing `is_in_sync` and per-tool `SnapshotDiffItem` entries:

| Status | Meaning |
| :--- | :--- |
| `matched` | The target runtime version in the snapshot matches the local installation. |
| `version_mismatch` | The tool is installed locally, but its active/available version differs from the snapshot. |
| `missing_locally` | The snapshot requires a tool/version pair not currently installed on this machine. |
| `extra_locally` | A runtime is installed on the host that is not recorded in the reference snapshot. |

---

## 3. Desktop UI & CLI Usage

### Desktop UI
1. Click **Snapshots** in the header toolbar to open the Workspace Snapshots dialog.
2. Enter a profile name (for example, `team-baseline`) and click **Capture**.
3. Click the **Compare** icon beside any saved snapshot to inspect live drift, or **Copy JSON** to share the lockfile.

### Headless CLI
```bash
# Capture the current environment into SQLite and print summary JSON
devignite snapshot team-baseline

# Export scoped sandbox variables in .env format
devignite export-env global
```
