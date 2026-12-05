# Changelog

All notable changes to DevIgnite will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [0.5.0] - 2026-12-05

### Added
- Cross-platform release URL resolution (`resolve_download_url`) for Windows, macOS, and Linux targets (`x86_64` and `aarch64`).
- Real-time `download-progress` event streaming with `DownloadProgressBar` UI meter and verified SHA-256 checksum persistence.
- Selective archive cache inspection and pruning (`list_cache_entries`, `delete_cache_entry`, `CacheManagerModal`).
- Interoperable `.tool-versions` parser, serializer, and settings converter (`import_tool_versions`, `export_tool_versions_cmd`).
- Idempotent Unix shell profile patching (`patch_shell_profile`) and safe directory junction/symlink removal (`remove_symlink`).
- Extended headless CLI subcommands (`pin`, `env`, `cache-clear`), host system metadata command (`get_system_info`), `ActivityLogModal`, and `ShortcutsHelpModal`.
- Stale/empty runtime directory detection in DevIgnite Doctor (`detect_empty_runtime_dirs`) and SQLite-persisted theme preferences.

### Fixed
- Resolved `.tar.gz` vs `.zip` archive filename detection in `install_runtime` instead of hardcoding `.zip`.
- Guarded pinned runtimes from uninstallation and automatically cleaned up active symlinks in `~/.devignite/bin/` during `uninstall_runtime`.

---

## [0.4.0] - 2026-12-03

### Added
- Headless CLI execution handlers (`list`, `use <tool> <version>`, `doctor`) backed by SQLite and sandbox modules.
- Sandboxed Environment Variables manager (`sandbox_env_vars` schema v3) and `EnvVarsModal` UI.
- Shell initialization script generator for PowerShell, Bash, Zsh, and Fish (`ShellSetupModal`).
- Semantic version parser/comparator (`installer/semver.rs`), runtime version pinning (`runtime_pins` schema v4), and activity audit logging.
- Live PATH registration checks, directory write permission probes, symlink target inspection, and full JSON diagnostics export in `DoctorPanel`.
- Disk integrity verification command (`verify_runtime_integrity`) and verification controls in `RuntimeCard`.

### Fixed
- Configured Tailwind CSS v4 PostCSS plugin (`@tailwindcss/postcss`) so `npm run build` compiles cleanly.
- Locked `winreg` v0.52.0 in `src-tauri/Cargo.lock`.

---

## [0.3.0] - 2026-09-04

### Added
- Implemented `get_system_config` and `set_system_config` Tauri backend commands for SQLite configuration management.
- Implemented `clear_cache` command to flush `~/.devignite/cache/` on demand.
- Added global error reporting state and dismissible alert banner in React frontend.
- Added manual runtime list refresh trigger to synchronization view.
- Added Auto-Fix metadata flags to DevIgnite Doctor diagnostics.

---

## [0.2.0] - 2026-08-22

### Added
- Multi-runtime support for Go, Python standalone binaries, and Rust toolchains.
- Dynamic runtime installer text inputs for arbitrary semver releases.
- Windows PATH registry injection via `winreg` writing to `HKCU\Environment\Path`.
- Broadcast of `WM_SETTINGCHANGE` across `HWND_BROADCAST` without requiring system reboot.
- Switch version and uninstall runtime IPC commands.

---

## [0.1.0] - 2026-08-20

### Added
- Initial project scaffolding with Tauri v2 + React + TypeScript + Tailwind CSS.
- Core Sandboxed Symlink Engine for Windows NTFS Junctions and POSIX links.
- Streaming HTTP download pipeline with SHA-256 integrity verification.
- Zip-Slip path-traversal prevention for `.zip` and `.tar.gz` extraction.
- Embedded SQLite state database tracking installed runtimes and active symlinks.
- DevIgnite Doctor diagnostics panel for detecting PATH collisions and orphaned links.
