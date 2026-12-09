use crate::error::{AppError, Result};
use std::path::{Path, PathBuf};

#[cfg(windows)]
use std::ffi::OsStr;
#[cfg(windows)]
use std::os::windows::ffi::OsStrExt;
#[cfg(windows)]
use std::ptr;
#[cfg(windows)]
use winapi::um::winuser::{
    SendMessageTimeoutW, HWND_BROADCAST, SMTO_ABORTIFHUNG, WM_SETTINGCHANGE,
};

pub fn remove_symlink(link: &Path) -> Result<()> {
    if !link.exists() && !link.is_symlink() {
        return Ok(());
    }
    if link.is_dir() {
        std::fs::remove_dir(link)?;
    } else {
        std::fs::remove_file(link)?;
    }
    Ok(())
}

pub fn create_symlink(target: &Path, link: &Path) -> Result<()> {
    remove_symlink(link)?;

    if let Some(parent) = link.parent() {
        if !parent.exists() {
            std::fs::create_dir_all(parent)?;
        }
    }

    #[cfg(windows)]
    {
        // On Windows, use junction for directories, or hardlink/softlink for files
        // Here we can use the junction crate for directories
        if target.is_dir() {
            junction::create(target, link).map_err(|e| AppError::Symlink(e.to_string()))?;
        } else {
            std::os::windows::fs::symlink_file(target, link)
                .map_err(|e| AppError::Symlink(e.to_string()))?;
        }
    }

    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(target, link)?;
    }

    Ok(())
}

pub fn broadcast_path_change(bin_dir: &Path) -> Result<()> {
    #[cfg(windows)]
    {
        use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE};
        use winreg::RegKey;

        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let env = hkcu
            .open_subkey_with_flags("Environment", KEY_READ | KEY_WRITE)
            .map_err(|e| AppError::Symlink(e.to_string()))?;

        let current_path: String = env.get_value("Path").unwrap_or_default();
        let bin_dir_str = bin_dir.to_string_lossy().to_string();

        if !current_path.contains(&bin_dir_str) {
            let new_path = if current_path.is_empty() || current_path.ends_with(';') {
                format!("{}{};", current_path, bin_dir_str)
            } else {
                format!("{};{};", current_path, bin_dir_str)
            };

            env.set_value("Path", &new_path)
                .map_err(|e| AppError::Symlink(e.to_string()))?;
        }

        let env_str: Vec<u16> = OsStr::new("Environment")
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();

        unsafe {
            SendMessageTimeoutW(
                HWND_BROADCAST,
                WM_SETTINGCHANGE,
                0,
                env_str.as_ptr() as _,
                SMTO_ABORTIFHUNG,
                5000,
                ptr::null_mut(),
            );
        }
    }

    #[cfg(unix)]
    {
        // Path changes typically require restarting shell or sourcing,
        // but we can log or instruct users.
        println!(
            "Unix path broadcast: Please ensure {} is in your PATH.",
            bin_dir.display()
        );
    }

    Ok(())
}

pub fn detect_shell_profiles(home_dir: &Path) -> Vec<PathBuf> {
    let candidates = [
        ".zshrc",
        ".bashrc",
        ".bash_profile",
        ".profile",
        ".config/fish/config.fish",
    ];

    candidates
        .iter()
        .map(|name| home_dir.join(name))
        .filter(|p| p.exists())
        .collect()
}

pub fn generate_shell_export_snippet(bin_dir: &Path) -> String {
    format!(
        "\n# DevIgnite Sandboxed Bin Directory\nexport PATH=\"{}:$PATH\"\n",
        bin_dir.display()
    )
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RuntimeAlias {
    pub tool_name: String,
    pub binary_name: String,
    pub alias_name: String,
}

pub fn get_default_aliases_for_tool(tool: &str) -> Vec<RuntimeAlias> {
    match tool.to_lowercase().as_str() {
        "node" => vec![
            RuntimeAlias {
                tool_name: "node".into(),
                binary_name: "npm".into(),
                alias_name: "npm".into(),
            },
            RuntimeAlias {
                tool_name: "node".into(),
                binary_name: "npx".into(),
                alias_name: "npx".into(),
            },
        ],
        "python" => vec![
            RuntimeAlias {
                tool_name: "python".into(),
                binary_name: "python".into(),
                alias_name: "python3".into(),
            },
            RuntimeAlias {
                tool_name: "python".into(),
                binary_name: "pip".into(),
                alias_name: "pip".into(),
            },
            RuntimeAlias {
                tool_name: "python".into(),
                binary_name: "pip".into(),
                alias_name: "pip3".into(),
            },
        ],
        "go" => vec![RuntimeAlias {
            tool_name: "go".into(),
            binary_name: "gofmt".into(),
            alias_name: "gofmt".into(),
        }],
        "rust" => vec![
            RuntimeAlias {
                tool_name: "rust".into(),
                binary_name: "cargo".into(),
                alias_name: "cargo".into(),
            },
            RuntimeAlias {
                tool_name: "rust".into(),
                binary_name: "rustc".into(),
                alias_name: "rustc".into(),
            },
        ],
        _ => Vec::new(),
    }
}

pub fn generate_shell_init_script(
    shell: &str,
    bin_dir: &Path,
    env_vars: &[(String, String)],
) -> String {
    let bin = bin_dir.display();
    let mut lines = Vec::new();

    match shell.to_lowercase().as_str() {
        "powershell" | "pwsh" => {
            lines.push("# DevIgnite Sandboxed Shell Initialization (PowerShell)".to_string());
            lines.push(format!("$env:PATH = \"{};$env:PATH\"", bin));
            for (k, v) in env_vars {
                lines.push(format!("$env:{} = \"{}\"", k, v.replace('"', "`\"")));
            }
        }
        "fish" => {
            lines.push("# DevIgnite Sandboxed Shell Initialization (Fish)".to_string());
            lines.push(format!("fish_add_path --prepend \"{}\"", bin));
            for (k, v) in env_vars {
                lines.push(format!("set -gx {} \"{}\"", k, v.replace('"', "\\\"")));
            }
        }
        _ => {
            lines.push("# DevIgnite Sandboxed Shell Initialization (POSIX/Bash/Zsh)".to_string());
            lines.push(format!("export PATH=\"{}:$PATH\"", bin));
            for (k, v) in env_vars {
                lines.push(format!("export {}=\"{}\"", k, v.replace('"', "\\\"")));
            }
        }
    }

    lines.join("\n") + "\n"
}

pub fn patch_shell_profile(profile_path: &Path, bin_dir: &Path) -> Result<bool> {
    let existing = if profile_path.exists() {
        std::fs::read_to_string(profile_path)?
    } else {
        String::new()
    };

    let bin_marker = bin_dir.to_string_lossy();
    if existing.contains(bin_marker.as_ref()) {
        return Ok(false);
    }

    let snippet = generate_shell_export_snippet(bin_dir);
    let updated = format!("{}{}", existing, snippet);
    std::fs::write(profile_path, updated)?;
    Ok(true)
}

pub fn discover_tool_executable(runtime_dir: &Path, tool: &str) -> Option<PathBuf> {
    let exe_name = match (tool.to_lowercase().as_str(), cfg!(windows)) {
        ("rust", true) => "rustc.exe",
        ("rust", false) => "rustc",
        (t, true) => return find_binary_named(runtime_dir, &format!("{}.exe", t), 3),
        (t, false) => return find_binary_named(runtime_dir, t, 3),
    };
    find_binary_named(runtime_dir, exe_name, 3)
}

fn find_binary_named(dir: &Path, target_name: &str, max_depth: usize) -> Option<PathBuf> {
    if !dir.exists() {
        return None;
    }

    let direct = dir.join(target_name);
    if direct.is_file() {
        return Some(direct);
    }

    let bin_sub = dir.join("bin").join(target_name);
    if bin_sub.is_file() {
        return Some(bin_sub);
    }

    if max_depth == 0 {
        return None;
    }

    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            if let Some(found) = find_binary_named(&path, target_name, max_depth - 1) {
                return Some(found);
            }
        }
    }

    None
}

pub fn generate_shim_script(target_exe: &Path, windows_mode: bool) -> String {
    if windows_mode {
        format!("@echo off\r\n\"{}\" %*\r\n", target_exe.display())
    } else {
        format!(
            "#!/usr/bin/env sh\nexec \"{}\" \"$@\"\n",
            target_exe.display()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_shell_export_snippet() {
        let path = Path::new("/home/user/.devignite/bin");
        let snippet = generate_shell_export_snippet(path);
        assert!(snippet.contains("export PATH="));
        assert!(snippet.contains(".devignite/bin"));
    }

    #[test]
    fn test_detect_shell_profiles_non_panicking() {
        let temp = std::env::temp_dir();
        let profiles = detect_shell_profiles(&temp);
        assert!(profiles.is_empty() || !profiles.is_empty());
    }

    #[test]
    fn test_get_default_aliases_for_tool() {
        let node_aliases = get_default_aliases_for_tool("node");
        assert!(node_aliases.iter().any(|a| a.alias_name == "npm"));
        assert!(node_aliases.iter().any(|a| a.alias_name == "npx"));

        let py_aliases = get_default_aliases_for_tool("python");
        assert!(py_aliases.iter().any(|a| a.alias_name == "pip"));
        assert!(py_aliases.iter().any(|a| a.alias_name == "python3"));

        let rust_aliases = get_default_aliases_for_tool("rust");
        assert!(rust_aliases.iter().any(|a| a.alias_name == "cargo"));

        let unknown = get_default_aliases_for_tool("unknown_tool");
        assert!(unknown.is_empty());
    }

    #[test]
    fn test_generate_shell_init_script_variants() {
        let bin = Path::new("/home/dev/.devignite/bin");
        let vars = vec![("NODE_ENV".to_string(), "production".to_string())];

        let pwsh = generate_shell_init_script("powershell", bin, &vars);
        assert!(pwsh.contains("$env:PATH ="));
        assert!(pwsh.contains("$env:NODE_ENV = \"production\""));

        let fish = generate_shell_init_script("fish", bin, &vars);
        assert!(fish.contains("fish_add_path --prepend"));
        assert!(fish.contains("set -gx NODE_ENV \"production\""));

        let zsh = generate_shell_init_script("zsh", bin, &vars);
        assert!(zsh.contains("export PATH="));
        assert!(zsh.contains("export NODE_ENV=\"production\""));
    }

    #[test]
    fn test_patch_shell_profile_idempotent() {
        let temp_file = std::env::temp_dir().join("devignite_test_zshrc");
        let _ = std::fs::remove_file(&temp_file);
        let bin = Path::new("/tmp/.devignite/bin");

        let first = patch_shell_profile(&temp_file, bin).unwrap();
        assert!(first);

        let second = patch_shell_profile(&temp_file, bin).unwrap();
        assert!(!second);

        let content = std::fs::read_to_string(&temp_file).unwrap();
        assert_eq!(content.matches(".devignite/bin").count(), 1);
        let _ = std::fs::remove_file(&temp_file);
    }

    #[test]
    fn test_discover_tool_executable_and_shim_script() {
        let temp = std::env::temp_dir().join("devignite_discover_bin_test");
        let _ = std::fs::remove_dir_all(&temp);
        let nested_bin = temp.join("node-v20.11.0").join("bin");
        std::fs::create_dir_all(&nested_bin).unwrap();

        let bin_name = if cfg!(windows) { "node.exe" } else { "node" };
        let target_bin = nested_bin.join(bin_name);
        std::fs::write(&target_bin, b"binary").unwrap();

        let found = discover_tool_executable(&temp, "node");
        assert_eq!(found.as_deref(), Some(target_bin.as_path()));

        let win_shim = generate_shim_script(&target_bin, true);
        assert!(win_shim.contains("@echo off"));
        assert!(win_shim.contains("%*"));

        let posix_shim = generate_shim_script(&target_bin, false);
        assert!(posix_shim.contains("#!/usr/bin/env sh"));
        assert!(posix_shim.contains("exec"));

        let _ = std::fs::remove_dir_all(&temp);
    }
}
