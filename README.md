<div align="center">
  <img src="assets/banner.png" alt="antico — pure Rust remote node daemon and MCP proxy over Tailscale" width="100%" />

  <br />

  <p>
    <a href="#build"><img src="https://img.shields.io/badge/rust-stable-0A0A0A?style=flat-square&labelColor=1A1A1A" alt="Rust" /></a>
    <a href="#tools"><img src="https://img.shields.io/badge/MCP-32_tools-0A0A0A?style=flat-square&labelColor=1A1A1A" alt="32 MCP tools" /></a>
    <a href="#security-model"><img src="https://img.shields.io/badge/network-Tailscale-0A0A0A?style=flat-square&labelColor=1A1A1A" alt="Tailscale" /></a>
    <a href="#windows-installer"><img src="https://img.shields.io/badge/windows-single_exe-0A0A0A?style=flat-square&labelColor=1A1A1A" alt="Windows single exe" /></a>
    <a href="#auto-update"><img src="https://img.shields.io/badge/updates-GitHub_Releases-0A0A0A?style=flat-square&labelColor=1A1A1A" alt="Auto-update" /></a>
    <img src="https://img.shields.io/badge/license-MIT-0A0A0A?style=flat-square&labelColor=1A1A1A" alt="MIT" />
  </p>

  <p>
    Control remote Windows and macOS laptops at full speed with zero Python, zero <code>uv</code>, and zero VC++ redistributables.<br />
    One static binary on each machine. Persistent HTTP/2 MCP proxy on your hub. Live desktop console built right in.
  </p>

  <p>
    <a href="https://github.com/antikohza/antico/releases/latest/download/antico-setup-windows-x64.exe">
      <img src="https://img.shields.io/badge/DOWNLOAD_WINDOWS_INSTALLER-v0.1.0-FAFAFA?style=for-the-badge&labelColor=0A0A0A" alt="Download Windows Installer" />
    </a>
  </p>

  <p>
    <sub>
      Direct binaries:
      <a href="https://github.com/antikohza/antico/releases/latest/download/antico-windows-x64.exe">antico-windows-x64.exe</a> ·
      <a href="https://github.com/antikohza/antico/releases/latest/download/antico-darwin-arm64">antico-darwin-arm64</a> ·
      <a href="https://github.com/antikohza/antico/releases/latest/download/SHA256SUMS.txt">SHA256SUMS.txt</a> ·
      <a href="https://github.com/antikohza/antico/releases/latest">All releases</a>
    </sub>
  </p>
</div>

---

## Architecture

```mermaid
flowchart LR
    Hub["Hub (Mac / MCP Client)"] -- "HTTPS · Tailscale ACLs" --> Serve["tailscale serve :443"]
    Serve -- "127.0.0.1:8765" --> Daemon["antico daemon (Rust)"]
    Daemon --- UI["/ui · Live Desktop Console"]
    Daemon --- Tools["32 Native MCP Tools"]
    GH["GitHub Releases"] -. "SHA-256 verified auto-update" .-> Daemon
```

- **Controller side:** `antico proxy` holds a persistent HTTP/2 keep-alive connection to each laptop (huge win over high-latency links), or `antico fleet` multiplexes all laptops behind one MCP entry.
- **Node side:** `antico serve` binds strictly to `127.0.0.1:8765`, exposed privately via `tailscale serve --bg`. A separate `antico-boot` `SYSTEM` task binds `127.0.0.1:8767` (`tailscale serve --https=8443`) for pre-login access. No public ports, no firewall rules, no runtime dependencies.

## Highlights

- **Single static binary (`antico.exe`):** cross-compiled from macOS via `cargo-xwin` with `+crt-static` (zero `VCRUNTIME140.dll` dependency).
- **Bare-PC Windows installer (`antico-setup.exe`):** pure monochrome B&W installer (dark mode default, light toggle) that embeds both `antico.exe` (zlib-9 compressed) and the official Tailscale amd64 MSI. Fresh laptop needs nothing pre-installed.
- **Full disk & admin control:** native Win32 GDI screen capture (`PerMonitorV2` DPI aware), mouse/keyboard/hotkey injection, clipboard sync, NTFS-safe file ops (junction nofollow, readonly delete), Job-Object process isolation (`KILL_ON_JOB_CLOSE`), and locale-independent networking/services inspection.
- **Embedded Web UI (`/ui`):** zero-external-asset dark-mode desktop console baked into the binary (`GET /` → `307 /ui`). Bearer token lives in `sessionStorage` only — zero secrets embedded in HTML.
- **Always-on keep-awake:** holds `SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED)` on Windows or `caffeinate` on macOS (`prevent_sleep`), disables AC+DC sleep/hibernate/lid-close and NIC power-saving, and sets Modern Standby `CONNECTIVITYINSTANDBY=1` — screen turns off normally while CPU + network stay alive.
- **Pre-login access:** registers an `antico-boot` `<BootTrigger>` `SYSTEM` task on `127.0.0.1:8767` exposed via `tailscale serve --https=8443` so rebooted laptops stay reachable at the login screen.
- **Auto-update from GitHub Releases:** opt-out toggle in the installer (default **on**) with SHA-256 verification, atomic Windows `.new`/`.old` swap with rollback, and delayed self-restart.
- **Multi-node fleet mode:** manage multiple machines (`spain-1`, `spain-2`, `win-gpu`) from a single MCP config with parallel `fleet_status` and `fleet_call`.

## Tools

`antico` exposes **32 MCP tools** (`31` when `agent_cmd` is not configured):

| Category | Tools |
| :--- | :--- |
| **Core & Jobs** | `peer_handshake`, `remote_exec` (fast/GPU lanes, UTF-8 safe), `wait_job`, `read_job_logs`, `cancel_job`, `list_jobs` |
| **Files** | `remote_file_read`, `remote_file_write` (atomic), `remote_file_edit`, `remote_file_stat`, `remote_file_transfer` (base64 + SHA-256), `fs_ops` (`mkdir`/`move`/`copy`/`delete`), `fs_search` (Unicode name + content grep) |
| **Desktop & GUI** | `capture_screen` (`monitor_id`, resize, JPEG/PNG), `list_monitors`, `mouse_action`, `keyboard_action` (Unicode / press / hotkey), `list_windows`, `window_action`, `clipboard_get`, `clipboard_set` |
| **System & Ops** | `process_list`, `process_kill`, `service_list`, `service_control`, `net_info` (interfaces, Tailscale, listening ports), `power_action`, `open_target`, `toast_notify`, `env_info` (auto-redacts secrets) |
| **Updates & Agent** | `check_update` (check or apply GitHub release + restart), `delegate_agent_task` (isolated hop=1 `agent_cmd` runner with antico tokens stripped) |

## Windows Installer

For a clean Windows laptop with **no** Tailscale, Python, or VC++ runtime installed:

1. **Download the Tailscale amd64 MSI** into `setup/assets/tailscale-amd64.msi`.
2. **Build the static-CRT daemon payload first** (embedded by `setup/build.rs`):
   ```bash
   RUSTFLAGS="-C target-feature=+crt-static" cargo xwin build --release --target x86_64-pc-windows-msvc
   ```
3. **Build `antico-setup.exe`** with your baked Tailscale config:
   ```bash
   cd setup
   ANTICO_EMBED_AUTHKEY="tskey-auth-..." \
   ANTICO_EMBED_HUB_LOGIN="you@example.com" \
   ANTICO_EMBED_TAILNET="your-tailnet.ts.net" \
   ANTICO_UPDATE_REPO="owner/antico" \
   cargo xwin build --release --target x86_64-pc-windows-msvc
   ```
   Output: `setup/target/x86_64-pc-windows-msvc/release/antico-setup.exe`

**Alternative ways to supply the join key:**
- **Sidecar `join.key` (no rebuild per laptop):** drop a plain-text `join.key` (or `antico.key`) next to `antico-setup.exe`. It is wiped after setup succeeds.
- **Interactive / CLI:** if no key is baked or beside the exe, the installer shows a masked **Join code** input (or pass `--auth-key "tskey-auth-..."`).

Useful flags: `--node-id <name>`, `--hub <login>`, `--no-keep-awake`, `--allow-tagged`, `--no-auto-update`, `--light` / `--dark` / `--system-theme`, `--demo`.

## Build

```bash
# macOS native daemon
cargo build --release

# Windows x64 static-CRT daemon (from macOS via cargo-xwin)
RUSTFLAGS="-C target-feature=+crt-static" cargo xwin build --release --target x86_64-pc-windows-msvc
```

Run tests:

```bash
cargo test
cd setup && cargo test
```

## PowerShell Install (Existing Tailscale)

If Tailscale is already installed on the target laptop, copy `antico.exe` and `install/install_windows.ps1`, then run:

```powershell
.\install_windows.ps1 -NodeId spain-1 -TailscaleUser "you@example.com" -Workspace "pc=C:\" -DisableSleep
```

Optional flags: `-TailscaleAuthKey "tskey-auth-..."`, `-AllowTaggedPeers`.

Copy the laptop's `%USERPROFILE%\.antico\token` to `~/.antico/spain-1.token` (`chmod 600`) on your hub, then open `https://spain-1.<tailnet>.ts.net/ui` for live desktop control.

## Controller MCP Config

**Single node:**

```json
{
  "mcpServers": {
    "spain-1": {
      "command": "~/.local/bin/antico",
      "args": [
        "proxy",
        "--peer-url", "https://spain-1.<tailnet>.ts.net",
        "--token-file", "~/.antico/spain-1.token"
      ]
    }
  }
}
```

**Fleet mode (`~/.antico/fleet.json`):**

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
      "command": "~/.local/bin/antico",
      "args": ["fleet", "--config", "~/.antico/fleet.json"]
    }
  }
}
```

## Auto-Update

Auto-update is **on by default** (toggleable in the installer and via `auto_update` in `~/.antico/config.json`):

```json
{
  "auto_update": true,
  "update_repo": "owner/antico",
  "update_interval_mins": 360
}
```

- Polls `https://api.github.com/repos/<owner>/<repo>/releases/latest` 60s after startup, then every `update_interval_mins` (min `15`).
- Matches release assets by platform (`antico-windows-x64.exe` / `antico.exe`, `antico-darwin-arm64` / `antico`, etc.).
- Strictly verifies SHA-256 when `<asset>.sha256` or `SHA256SUMS.txt` is present in the release.
- Replaces the binary safely (`.new`/`.old` swap with rollback on Windows) and restarts cleanly.
- Trigger or check on demand from your hub via MCP:
  ```json
  { "name": "check_update", "arguments": { "apply": false } }
  ```

Set `ANTICO_GITHUB_TOKEN` only if polling a private repository.

## Power & Pre-Login

Always-on keep-awake is **on by default** (installer toggle **Keep it always on (no sleep)**, `--no-keep-awake`, or `prevent_sleep` in `~/.antico/config.json`):

- **Runtime keep-awake:** holds `SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED)` on Windows or `caffeinate` on macOS — the screen can still turn off normally while CPU and network stay alive.
- **OS power policy (Windows):** disables AC+DC sleep, hibernate (`powercfg /hibernate off`), and lid-close sleep, sets Modern Standby `CONNECTIVITYINSTANDBY=1` (AC+DC), and disables NIC power-saving (best-effort). Applies in both `antico-setup.exe` and `install_windows.ps1 -DisableSleep`.
- **Pre-login access (`antico-boot`):** registers a `<BootTrigger>` scheduled task running as `SYSTEM` on `127.0.0.1:8767`, exposed via `tailscale serve --https=8443` (best-effort), so rebooted laptops at the login screen remain reachable before sign-in.

> Note: True power-off or a 0% battery still requires BIOS wake or LAN Wake-on-LAN.

## Security Model

- **Unique bearer token per node:** constant-time verified, stored `chmod 600` on macOS and locked down to `SYSTEM`, `Administrators`, and the user via `icacls` on Windows.
- **Loopback + Tailscale only:** binds to `127.0.0.1`; rejects non-loopback/non-CGNAT origins.
- **One-way Tailscale ACLs:** allow only your hub identity to reach tagged remote nodes — block remote nodes from reaching your hub or each other.
- **Identity allowlist + whois:** case-insensitive `Tailscale-User-Login` check with cached async `tailscale whois` for tagged peers.
- **Audit log:** JSONL log at `~/.antico/audit.jsonl` (including failed `401`/`403` attempts), with bearer tokens automatically redacted.

## Verify

```bash
antico doctor --peer-url https://spain-1.<tailnet>.ts.net --token-file ~/.antico/spain-1.token
```

## Brand Assets

Pure monochrome assets extracted straight from [`setup/src/ui.rs`](setup/src/ui.rs):

<p>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo-dark.svg" />
    <img src="assets/logo.svg" alt="antico logo" width="160" />
  </picture>
</p>

- [`assets/banner.png`](assets/banner.png) / [`assets/banner.svg`](assets/banner.svg) — README hero banner
- [`assets/logo.svg`](assets/logo.svg) / [`assets/logo-dark.svg`](assets/logo-dark.svg) — full twin-ring mark (`draw_hero_mark`)
- [`assets/logo-mark.svg`](assets/logo-mark.svg) / [`assets/logo.png`](assets/logo.png) — compact mark & app icon (`draw_mini_mark`)

## License

MIT
