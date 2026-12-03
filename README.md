# DevIgnite

DevIgnite is a high-performance, cross-platform developer environment manager (Windows, macOS, Linux) that installs, manages, and switches between programming language runtimes (**Node.js**, **Python**, **Go**, and **Rust**) using a sandboxed symlink routing engine that eliminates System `PATH` pollution.

---

## Key Features

- **Zero-Pollution Sandboxed Routing**: All language installations live under `~/.devignite/runtimes/<tool>/<version>/`, while only `~/.devignite/bin/` is added to your user `PATH`.
- **Instant Version Switching**: Atomically updates NTFS junctions / soft symlinks (Windows) or POSIX symbolic links (macOS/Linux) and broadcasts `WM_SETTINGCHANGE` on Windows so shells pick up changes immediately.
- **Security-First Pipeline**: Real-time SHA-256 checksum verification, Zip-Slip path-traversal protection for `.zip` and `.tar.gz`, and built-in EOL vulnerability advisories.
- **Project Environment Profiles (`.devigniterc.json`)**: Auto-detect workspace runtime versions and activate them together.
- **Sandboxed Environment Variables**: Manage scoped global and per-runtime variables inside SQLite with ready-to-copy PowerShell, Bash, Zsh, and Fish initialization snippets.
- **DevIgnite Doctor Diagnostics**: Inspect live `PATH` registration, global binary collisions, directory permissions, symlink targets, and run one-click Auto-Fix or export full JSON diagnostic bundles.
- **Dual Mode (Desktop GUI + Headless CLI)**: Built with Tauri v2 + React + TypeScript + Zustand, plus headless CLI commands (`list`, `use`, `doctor`).

---

## Directory Layout

```text
~/.devignite/
├── devignite.db            # Embedded SQLite state, pins, env vars, and audit logs
├── bin/                    # Single directory registered in user PATH
├── cache/                  # Downloaded archive staging folder
└── runtimes/               # Versioned isolated language runtimes
```

---

## Getting Started

```bash
# Clone the repository
git clone https://github.com/Madhu-36/DevIgnite.git
cd DevIgnite

# Install frontend dependencies
npm install

# Run production frontend build check
npm run build

# Run desktop app in development mode
npm run tauri dev
```

For architecture details, CLI documentation, and benchmarks, see:
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)
- [docs/CLI_REFERENCE.md](docs/CLI_REFERENCE.md)
- [docs/MULTI_LANGUAGE_SETUP.md](docs/MULTI_LANGUAGE_SETUP.md)
- [docs/BENCHMARKS.md](docs/BENCHMARKS.md)
- [SECURITY.md](SECURITY.md)

---

## Contributing

Contributions are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) before opening a pull request.
