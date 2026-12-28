# antico

Zero-dependency, single-binary Rust remote machine daemon and MCP proxy over Tailscale. Built as a faster, leaner, cross-platform replacement for Python-based bridge setups — no Python, no `uv`, no venvs on remote Windows laptops.

## Why `antico` beats `antigravity-bridge`

- **Single static binary (`antico.exe`)**: cross-compiled straight from macOS via `cargo-xwin`, zero runtime dependencies on employee machines.
- **Persistent HTTP/2 keep-alive proxy**: reuses TLS/TCP connections across tool calls (huge speedup over Spain ↔ India latency vs re-initializing TLS + MCP every call).
- **Configurable MagicDNS override (`--resolve host=ip`)**: no hardcoded hostnames/IPs.
- **Multi-node Fleet mode (`antico fleet`)**: control all laptops (`spain-1`, `spain-2`, `win-gpu`, etc.) from one MCP entry with parallel `fleet_status` + `fleet_call`.
- **Upgraded native tooling (31 tools, 30 without `agent_cmd`)**:
  - Core & jobs: `peer_handshake`, `remote_exec`, `wait_job`, `read_job_logs`, `cancel_job`, `list_jobs` (two-lane fast/GPU semaphores, Windows Job Objects `KILL_ON_JOB_CLOSE`, Unix process groups, UTF-8 safe logs, `tail`, env overrides, timeouts, token redaction)
  - Files: `remote_file_read`, `remote_file_write` (atomic), `remote_file_edit` (exact patch), `remote_file_stat` (stat/list dir), `remote_file_transfer` (base64 + SHA-256), `fs_ops` (`mkdir`/`move`/`copy`/`delete`, denied-prefix + workspace checks on both `src` and `dst`), `fs_search` (fast iterative name + ≤2 MiB content grep)
  - Desktop & GUI: `capture_screen` (native Win32 GDI / macOS `screencapture` with resize + JPEG/PNG compression), `list_monitors`, `mouse_action` (`move`/`click`/`double_click`/`down`/`up`/`drag`/`scroll`/`position`), `keyboard_action` (`type` Unicode / `press` / `hotkey`), `list_windows`, `window_action` (`focus`/`minimize`/`maximize`/`restore`/`close`), `clipboard_get`, `clipboard_set`
  - Processes & sysadmin: `process_list`, `process_kill`, `service_list`, `service_control` (`start`/`stop`/`restart`), `net_info` (interfaces, Tailscale status, listening TCP ports), `power_action` (`lock`/`sleep`/`restart`/`shutdown`/`display_off`/`keep_awake_status`; `sleep`/`restart`/`shutdown` require `confirm: true`), `open_target`, `toast_notify`, `env_info` (auto-redacts sensitive env keys)
  - Delegation: `delegate_agent_task` (configurable `agent_cmd` template with antico tokens stripped, hop=1 isolation)
- **Built-in Web UI (`/ui`)**: zero-external-asset dark-mode operator console embedded in the binary (`GET /` redirects to `/ui`). Authenticate with the node bearer token (stored in `sessionStorage` only; zero secrets embedded in HTML) to get a live desktop viewer with mouse/keyboard/hotkey injection, clipboard sync, window switcher, quick terminal drawer, and process manager.
- **Zero-trust auth + audit**: constant-time bearer token check, loopback/Tailscale CGNAT origin check, `Tailscale-User-Login` allowlist + 60s-cached async `tailscale whois` for tagged peers, JSONL audit log (`~/.antico/audit.jsonl`), gzip response compression.

## Build

```bash
# macOS native
cargo build --release

# Windows x64 cross-compile (from macOS using cargo-xwin)
cargo xwin build --release --target x86_64-pc-windows-msvc
```

## Deploy on a remote Windows laptop (e.g. Spain)

### All-in-One Bare-PC Windows Installer (`antico-setup.exe`)

For a fresh Windows PC with **zero** Tailscale, Python, or VC++ redistributables installed, build the single self-contained `antico-setup.exe` from macOS. It statically links the CRT (`+crt-static`, zero `VCRUNTIME140.dll` dependency) and embeds both `antico.exe` (zlib-9 compressed) and the official Tailscale amd64 MSI (`setup/assets/tailscale-amd64.msi`).

1. **Build the static-CRT `antico.exe` payload first** (required by `setup/build.rs`):
   ```bash
   RUSTFLAGS="-C target-feature=+crt-static" cargo xwin build --release --target x86_64-pc-windows-msvc
   ```
2. **Build `antico-setup.exe`** (pick one way to supply the Tailscale join key):
   - **Pre-baked single-use auth key (recommended for 2-click zero-prompt installs):**
     ```bash
     cd setup
     ANTICO_EMBED_AUTHKEY="tskey-auth-..." cargo xwin build --release --target x86_64-pc-windows-msvc
     ```
   - **Sidecar `join.key` (no rebuild per laptop):** build without `ANTICO_EMBED_AUTHKEY`, then drop a plain-text `join.key` (or `antico.key`) containing a single-use `tskey-auth-...` key next to `antico-setup.exe`. The installer wipes (zero-overwrites + deletes) the sidecar file once setup succeeds.
   - **Interactive / CLI fallback:** if Tailscale is not signed in and no pre-baked/sidecar/CLI key is present, `antico-setup.exe` shows a masked **Join code** field on Screen 01 (or accepts `--auth-key "tskey-auth-..."`).

Output binary: `setup/target/x86_64-pc-windows-msvc/release/antico-setup.exe` (also supports `--node-id <name>`, `--hub <login>`, `--light` / `--dark` / `--system-theme`, and `--demo`).

### PowerShell script (existing Tailscale)

Alternatively, copy `target/x86_64-pc-windows-msvc/release/antico.exe` and `install/install_windows.ps1` onto the laptop, then run:

```powershell
.\install_windows.ps1 -NodeId spain-1 -TailscaleUser "you@example.com" -Workspace "work=C:\work" -DisableSleep
```

(Optionally pass `-TailscaleAuthKey "tskey-auth-..."` to auto-join your tailnet, `-AllowTaggedPeers` if you use Tailscale tags/ACLs, and `-DisableSleep` to set `powercfg /change standby-timeout-ac 0`.)

Copy each laptop's `%USERPROFILE%\.antico\token` into `~/.antico/spain-1.token` (chmod 600) on your Mac.

Open `https://spain-1.<tailnet>.ts.net/ui` in your browser and paste the node's bearer token for live desktop control.

### Spain deployment checklist (security hardening)
- **Unique token per node**: generate and store a separate bearer token for every laptop (`~/.antico/<node-id>.token`, `chmod 600` on macOS, restricted ACL via `icacls` on Windows). Never reuse tokens across machines.
- **One-way Tailscale ACLs**: allow only your controller identity/tag (`tag:controller` or your login) to reach `tag:remote-node:443`; do **not** allow remote laptops to initiate connections back to your Mac or to each other.
- **Dedicated Tailscale tags**: tag remote nodes (e.g., `tag:spain-node`) with key expiry managed intentionally and pass `-AllowTaggedPeers` only when needed.
- **Loopback + Tailscale Serve only**: keep `bind_host` set to `127.0.0.1` and expose exclusively via `tailscale serve --bg http://127.0.0.1:8765` (no public port forwards or Windows Firewall allow rules).
- **Power & uptime**: run with `-DisableSleep` (or verify `power_action` `keep_awake_status`), keep laptops on AC power, and test `antico doctor` + `/ui` before handoff.
- **Note on multi-monitor**: `capture_screen` captures the primary monitor; use `list_monitors` to inspect virtual-desktop coordinates for secondary displays.

## Controller MCP config

### Per-node entries
```json
{
  "mcpServers": {
    "spain-1": {
      "command": "/Users/kohza/.local/bin/antico",
      "args": ["proxy", "--peer-url", "https://spain-1.<tailnet>.ts.net", "--token-file", "/Users/kohza/.antico/spain-1.token"]
    }
  }
}
```

### Single fleet entry (`~/.antico/fleet.json`)
```json
{
  "nodes": {
    "spain-1": { "peer_url": "https://spain-1.<tailnet>.ts.net", "token_file": "~/.antico/spain-1.token" },
    "spain-2": { "peer_url": "https://spain-2.<tailnet>.ts.net", "token_file": "~/.antico/spain-2.token" }
  }
}
```
```json
{
  "mcpServers": {
    "antico-fleet": {
      "command": "/Users/kohza/.local/bin/antico",
      "args": ["fleet", "--config", "/Users/kohza/.antico/fleet.json"]
    }
  }
}
```

## Verify

```bash
antico doctor --peer-url https://spain-1.<tailnet>.ts.net --token-file ~/.antico/spain-1.token
```
