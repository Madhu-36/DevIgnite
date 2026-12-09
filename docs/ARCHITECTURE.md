# DevIgnite Architecture Specification

DevIgnite is a high-performance, cross-platform developer environment manager engineered to install, orchestrate, and switch between programming language runtimes (Node.js, Python, Rust, Go) via a sandboxed symlink routing engine without polluting the global OS `PATH`.

---

## 1. High-Level Architecture Overview

DevIgnite decouples runtime storage from binary discovery by routing all active executables through a single directory added to the user's `PATH`.

```mermaid
graph TD
    UI[React Dashboard - Tauri Frontend] -->|Tauri IPC Bridge| Backend[Rust Core Engine]
    Backend --> DB[(SQLite Embedded DB)]
    Backend --> Installer[Download & Security Pipeline]
    Backend --> Sandbox[Symlink Sandbox Engine]
    Backend --> Doctor[Diagnostics & Health Doctor]
    Backend --> Snapshot[Workspace Snapshots & Diffs]
    
    Installer -->|Stream & SHA256| Storage["~/.devignite/runtimes/<tool>/<version>"]
    Sandbox -->|Junctions / Soft Links| BinDir["~/.devignite/bin/"]
    BinDir -->|Single PATH Entry| Shell[User Terminal / IDE Shell]
```

---

## 2. Directory Hierarchy

```text
~/.devignite/
├── devignite.db            # Embedded SQLite tracking metadata & active runtimes
├── bin/                    # Active symlinks/junctions exposed to user PATH
│   ├── node.exe -> ~/.devignite/runtimes/node/20.11.0/node.exe
│   ├── npm.exe  -> ~/.devignite/runtimes/node/20.11.0/npm.exe
│   └── python.exe -> ~/.devignite/runtimes/python/3.12.1/python.exe
├── cache/                  # Downloaded archive cache (.zip, .tar.gz, etc.)
└── runtimes/               # Immutable unpacked runtime storage
    ├── node/
    │   ├── 18.19.0/
    │   └── 20.11.0/
    ├── python/
    │   └── 3.12.1/
    ├── go/
    │   └── 1.22.0/
    └── rust/
        └── 1.76.0/
```

---

## 3. Subsystem Breakdown

### 3.1 Sandboxed Symlink Engine (`src-tauri/src/sandbox/`)
- **Windows Implementation**: Employs native NTFS directory junctions and soft symlinks. Automatically falls back to directory junctions if developer mode or elevated permissions are unavailable.
- **Unix Implementation**: Employs POSIX-compliant atomic relative/absolute symbolic links.
- **OS PATH Injection**:
  - Windows: Writes `~/.devignite/bin` to `HKEY_CURRENT_USER\Environment\Path` and broadcasts `WM_SETTINGCHANGE` across `HWND_BROADCAST`.
  - Unix: Inspects `.zshrc`, `.bashrc`, and `.config/fish/config.fish` to prepend `~/.devignite/bin`.

### 3.2 Security & Download Pipeline (`src-tauri/src/installer/`)
- **Cross-Platform URL Resolver (`resolver.rs`)**: Maps Node.js, Python (`python-build-standalone`), Go, and Rust releases across `windows`, `macos`, and `linux` (`x86_64`, `aarch64`) targets, selects `.zip` vs `.tar.gz` filenames safely via `semver::resolve_archive_filename`, and filters remote releases with `search_catalog`.
- **Streaming & Offline Verification**: Incoming byte streams are piped through `sha2::Sha256` digest calculators while emitting `download-progress` events over Tauri IPC. Cached bundles can be verified (`sha256_file_digest` / `verify_cache_entry_sha256`) and installed directly offline (`install_from_cached_archive`).
- **Zip-Slip Mitigation**: Archive extractors and entry previews (`list_archive_entries_preview`) validate every destination path against the base sandbox directory, rejecting entries containing `..` or leading directory separators.

### 3.3 DevIgnite Doctor & Binary Probing (`src-tauri/src/doctor/`, `src-tauri/src/sandbox/`)
- Detects dangling/orphaned symlinks in `~/.devignite/bin/` and empty runtime folders under `~/.devignite/runtimes/`.
- Inspects live `PATH` registration and flags conflicting global runtime binaries shadowing `~/.devignite/bin/`.
- Probes directory write permissions and inspects Windows Developer Mode registry flags.
- Computes an overall Sandbox Health Score (`0–100` via `calculate_health_score`) and executes direct non-shell binary probes (`probe_runtime_version`) via allowlisted version flags.
- Performs EOL vulnerability advisories (`check_runtime_advisories`) and offers programmatic auto-fix remediations and full JSON diagnostics export.

### 3.4 State Management & Database (`src-tauri/src/db/`)
Tracks state in an embedded SQLite database (`~/.devignite/devignite.db`) across five versioned migrations (`schema_migrations`):
- `installed_runtimes`: Tool name, semver string, install path, computed SHA-256 digest, and active symlink flag.
- `system_config`: User preferences (`auto_doctor`, `strict_checksum`, `theme`).
- `runtime_switch_history`: Audit trail of version switches.
- `sandbox_env_vars`: Scoped (`global`, `node`, `python`, `go`, `rust`) environment variables exportable to shells or `.env` format (`export_env_dotenv`).
- `runtime_pins`: Pinned default versions protected from accidental removal.
- `activity_logs`: Timestamped security & lifecycle audit trail (`INSTALL`, `SWITCH`, `PIN`, `UNINSTALL`, `SNAPSHOT`, `SNAPSHOT_DELETE`).
- `workspace_snapshots` (migration v5): Named portable JSON lockfiles pairing runtime versions with SHA-256 checksums and global env vars.

### 3.5 Project Workspace Configuration (`src-tauri/src/config/`)
Detects `.devigniterc`, `.devigniterc.json`, `.devignite.json`, and asdf-compatible `.tool-versions` files in the active directory for unified multi-runtime switching.

### 3.6 Workspace Snapshot Engine (`src-tauri/src/snapshot/`)
Builds reproducible `WorkspaceSnapshot` manifests (`build_snapshot`) from installed SQLite runtimes and compares saved snapshots against local state (`diff_snapshots`) using `matched`, `version_mismatch`, `missing_locally`, and `extra_locally` diff classifications.
