# Troubleshooting & Diagnostics Guide

This guide covers common host configuration issues detected by **DevIgnite Doctor** and steps to resolve them across Windows, macOS, and Linux.

---

## 1. Windows NTFS Junctions vs. Developer Mode

DevIgnite creates symbolic links inside `~/.devignite/bin/` pointing to versioned toolchains under `~/.devignite/runtimes/<tool>/<version>/`.

- **With Developer Mode or Administrator rights**: Windows allows native soft symbolic links directly.
- **Without elevation**: DevIgnite automatically falls back to **NTFS Directory Junctions** (`junction` crate) where applicable so standard developer accounts can switch runtimes cleanly without UAC prompts.
- **Verification**: Open **DoctorPanel** in the UI to inspect the `windows_developer_mode` flag and current `symlink_target`.

---

## 2. Global `PATH` Collisions

If a previously installed global runtime (for example, `C:\Program Files\nodejs\` or `/usr/local/bin/python3`) appears **before** `~/.devignite/bin/` in your `PATH`, shells resolve the global executable instead of DevIgnite's sandboxed shim.

1. Run **Scan System** in DevIgnite Doctor (or `devignite doctor` via CLI).
2. Inspect `potential_collisions` in the diagnostic output and ensure your Sandbox Health Score reaches `100/100`.
3. Click **Auto-Fix** on Windows to register `%USERPROFILE%\.devignite\bin` in `HKEY_CURRENT_USER\Environment\Path` and broadcast `WM_SETTINGCHANGE` (`HWND_BROADCAST`), then open a fresh terminal session.

---

## 3. Unix Shell Profile Patching

On macOS and Linux, `~/.devignite/bin` must appear ahead of system binary directories:

- Supported targets inspected by DevIgnite: `~/.zshrc`, `~/.bashrc`, and `~/.config/fish/config.fish`.
- Open the **Shell** modal in DevIgnite to copy or review idempotent initialization snippets for Bash, Zsh, or Fish, plus exported SQLite-backed `sandbox_env_vars`.

---

## 4. Windows Application Control (`os error 4551`) During Local Rust Builds

On hardened Windows endpoints managed by Smart App Control or Windows Defender Application Control (WDAC), compiling or running Rust procedural macros (`serde_derive`, `thiserror-impl`) may fail with:

```text
error: couldn't load ...proc_macro.dll: An Application Control policy has blocked this file. (os error 4551)
```

Workarounds:
- Run formatting checks (`cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check`) and frontend checks (`npx tsc --noEmit && npm run build`) locally.
- Execute full `cargo clippy --all-targets -- -D warnings` and `cargo test` in CI (`windows-latest`) or inside an approved build directory allowlisted by your endpoint administrator.

---

## 5. Offline Cache & Checksum Failures

- DevIgnite verifies SHA-256 digests (`sha2::Sha256`) during streaming installation and rejects corrupted downloads before extraction.
- Open **Archive Cache Manager** in the UI to compute live SHA-256 digests (`verify_cache_entry_sha256`), preview archive entries against Zip-Slip paths, or install directly from verified cached bundles.
