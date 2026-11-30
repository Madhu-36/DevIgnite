# Polyglot Multi-Language Setup with DevIgnite

DevIgnite enables managing Node.js, Python, Go, and Rust within a unified sandbox. This guide details best practices for configuring polyglot monorepos and local developer workstations.

---

## 1. Zero-Pollution PATH Architecture

Unlike traditional environments where every language installer modifies the machine-wide `PATH` (e.g. `C:\Program Files\nodejs`, `C:\Python312`, `C:\Program Files\Go\bin`), DevIgnite isolates all runtimes in:
```text
~/.devignite/runtimes/<tool>/<version>/
```
Only a single directory is registered in your user environment:
```text
~/.devignite/bin/
```
All tools (`node`, `npm`, `python`, `pip`, `go`, `cargo`) are routed through atomic directory junctions and symlinks inside this single directory.

---

## 2. Monorepo Configuration (`.devigniterc.json`)

To lock down runtime dependencies for a team repository, commit a `.devigniterc.json` in the root:

```json
{
  "name": "fullstack-platform",
  "runtimes": {
    "node": "20.11.0",
    "python": "3.12.1",
    "go": "1.22.0",
    "rust": "1.76.0"
  }
}
```

### Applying in One Click:
1. Open DevIgnite in the repository directory.
2. The **Project Environment** card will detect `.devigniterc.json`.
3. Click **Apply Project Runtimes** to switch all four active symlinks simultaneously.

---

## 3. Shell Verification

After activation, verify all runtimes in your preferred terminal:

```bash
$ node -v
v20.11.0

$ python --version
Python 3.12.1

$ go version
go version go1.22.0 windows/amd64

$ rustc --version
rustc 1.76.0 (07dca489a 2024-02-04)
```
