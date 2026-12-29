<div align="center">
  <img src="assets/banner.png" alt="antico — pure Rust remote node daemon, macOS Hub, and MCP proxy over Tailscale" width="100%" />

  <br />

  <p>
    <a href="#build"><img src="https://img.shields.io/badge/rust-stable-0A0A0A?style=flat-square&labelColor=1A1A1A" alt="Rust" /></a>
    <a href="#tools"><img src="https://img.shields.io/badge/MCP-33_tools-0A0A0A?style=flat-square&labelColor=1A1A1A" alt="33 MCP tools" /></a>
    <a href="#security-model"><img src="https://img.shields.io/badge/network-Tailscale-0A0A0A?style=flat-square&labelColor=1A1A1A" alt="Tailscale" /></a>
    <a href="#downloads"><img src="https://img.shields.io/badge/hub-macOS_arm64-0A0A0A?style=flat-square&labelColor=1A1A1A" alt="macOS Hub" /></a>
    <a href="#downloads"><img src="https://img.shields.io/badge/worker-Windows_%26_Mac-0A0A0A?style=flat-square&labelColor=1A1A1A" alt="Windows and Mac Worker" /></a>
    <img src="https://img.shields.io/badge/license-MIT-0A0A0A?style=flat-square&labelColor=1A1A1A" alt="MIT" />
  </p>

  <p>
    Full-machine control for remote Windows and macOS laptops over Tailscale — shipped as pure Rust binaries.<br />
    Native macOS menu bar Hub, simple employee status app (with built-in <strong>Stack</strong> mini-game), live MJPEG screen, activity feed, 33 MCP tools, and auto-updates. No runtimes. No open ports.
  </p>

  <p>
    <a href="https://github.com/antikohza/antico/releases/latest/download/Antico-macOS-arm64.zip">
      <img src="https://img.shields.io/badge/DOWNLOAD_HUB_(macOS)-v0.2.0-FAFAFA?style=for-the-badge&labelColor=0A0A0A" alt="Download Hub for macOS" />
    </a>
    &nbsp;&nbsp;
    <a href="https://github.com/antikohza/antico/releases/latest/download/antico-setup-windows-x64.exe">
      <img src="https://img.shields.io/badge/DOWNLOAD_WORKER_(WINDOWS)-v0.2.0-1A1A1A?style=for-the-badge&labelColor=0A0A0A" alt="Download Worker Installer for Windows" />
    </a>
  </p>

  <p>
    <sub>
      <a href="#downloads">All downloads</a> ·
      <a href="https://github.com/antikohza/antico/releases/latest/download/SHA256SUMS.txt">SHA256SUMS.txt</a> ·
      <a href="https://github.com/antikohza/antico/releases/latest">Release notes</a>
    </sub>
  </p>
</div>

---

## Downloads

### Hub (Your Mac — Controller & Fleet View)

| File | What it is |
| :--- | :--- |
| [**`Antico-macOS-arm64.zip`**](https://github.com/antikohza/antico/releases/latest/download/Antico-macOS-arm64.zip) | Native monochrome macOS menu bar app (`Antico.app`, hotkey `⌃⌥A`, popover + full Hub window + live screens + `Recent moves` + `Fix & reconnect`) |
| [**`antico-darwin-arm64`**](https://github.com/antikohza/antico/releases/latest/download/antico-darwin-arm64) | Core binary (`antico hub`, `antico fleet`, `antico proxy`, `antico repair`, `antico doctor`, `antico serve`) |

**Quick start (Mac Hub):**
1. Download [`antico-darwin-arm64`](https://github.com/antikohza/antico/releases/latest/download/antico-darwin-arm64) → install to `~/.local/bin/antico` (`chmod +x ~/.local/bin/antico`).
2. Unzip [`Antico-macOS-arm64.zip`](https://github.com/antikohza/antico/releases/latest/download/Antico-macOS-arm64.zip) → drag **`Antico.app`** to `/Applications` and launch it.
3. Hit **`⌃⌥A`** (or click the twin-ring icon in the menu bar) → **`+ Link laptop`** → paste the laptop name, `https://` MagicDNS link, and secret code.

### Worker (Employee / Remote Laptops — Windows & macOS)

| File | What it is |
| :--- | :--- |
| [**`antico-setup-windows-x64.exe`**](https://github.com/antikohza/antico/releases/latest/download/antico-setup-windows-x64.exe) | Bare-PC Windows installer (bundles `antico.exe`, `antico-app.exe` + Desktop `antico.lnk` with **Stack**, and official Tailscale MSI; zero pre-installed deps) |
| [**`antico-windows-x64.exe`**](https://github.com/antikohza/antico/releases/latest/download/antico-windows-x64.exe) | Standalone static-CRT Windows daemon binary (zero `VCRUNTIME140.dll` dependency) |
| [**`antico-app-windows-x64.exe`**](https://github.com/antikohza/antico/releases/latest/download/antico-app-windows-x64.exe) | Simple monochrome employee status app for Windows (`Connected` / `Not connected`, `Restart` / `Repair` / `Update antico`, built-in offline **Stack** mini-game) |
| [**`antico-app-darwin-arm64`**](https://github.com/antikohza/antico/releases/latest/download/antico-app-darwin-arm64) | Simple monochrome employee status app for Apple Silicon macOS (same UI + **Stack** game) |
| [**`antico-darwin-arm64`**](https://github.com/antikohza/antico/releases/latest/download/antico-darwin-arm64) | Standalone Apple Silicon macOS daemon binary |
| [**`SHA256SUMS.txt`**](https://github.com/antikohza/antico/releases/latest/download/SHA256SUMS.txt) | SHA-256 checksums for every release asset |

> Public release assets contain **zero embedded auth keys, emails, or tailnet names**. For bare-PC employee rollouts, drop a one-time `join.key` sidecar next to `antico-setup-windows-x64.exe` (or bake `ANTICO_EMBED_*` privately — never upload private installers).

---

## Architecture

```mermaid
flowchart LR
    Tray["Antico.app (macOS Menu Bar)"] --- Hub["antico hub (127.0.0.1:8780)"]
    MCP["MCP Client (antico fleet / proxy)"] -- "HTTPS · Tailscale ACLs" --> Serve["tailscale serve :443"]
    Hub -- "HTTPS · server-side tokens" --> Serve
    Serve -- "127.0.0.1:8765" --> Daemon["antico daemon (Rust)"]
    Daemon --- Stream["/stream (MJPEG) + /api/activity"]
    Daemon --- UI["/ui · Single-Node Console"]
    Daemon --- Tools["33 Native MCP Tools"]
    Emp["antico-app (Employee UI + Stack)"] -. "local /healthz" .-> Daemon
    GH["GitHub Releases"] -. "SHA-256 verified auto-update" .-> Daemon
```

- **Hub side (`antico hub` + `Antico.app`):** binds strictly to `127.0.0.1:8780`, holds all node bearer tokens **server-side only** in `~/.antico/fleet.json` (never sent to the UI), auto-discovers unpaired online tailnet peers, pushes live SSE updates, proxies MJPEG streams (with automatic `capture_screen` fallback for older daemons), and ships a zero-asset pure monochrome UI (dark default, light toggle, `?mode=popover` menu-bar sheet, `Watch only | Take control` live screen toggle, `Recent moves` activity tape, in-app snapshot modal, and `⌘K` palette).
- **Employee side (`antico-app`):** tiny pure-Rust `eframe` desktop app (`Connected` / `Not connected`, plain `What to do` steps, `Restart antico`, `Repair antico`, `Update antico`, and the built-in offline monochrome **Stack** game with high score saved locally). Zero technical jargon, embedded Geist/Geist Mono fonts, `CREATE_NO_WINDOW` hidden spawns and `MessageBoxW` driver fallback on Windows.
- **Worker daemon (`antico serve`):** binds strictly to `127.0.0.1:8765`, exposed privately via `tailscale serve --bg`. Optional `antico-boot` `SYSTEM` task binds `127.0.0.1:8767` for pre-login access. No public ports, no firewall rules, no runtime dependencies.

## What's New in `v0.2.0`

- **Mac Hub (`antico hub` + `Antico.app`):** native Swift/AppKit menu bar shell (`⌃⌥A` hotkey, twin-ring tray mark + status dot, zero-flash dark popover, resizable full Hub window, native notifications, auto-starts hub if stopped).
- **Employee Desktop App (`desktop-app/`):** standalone pure monochrome status app for Windows & macOS with built-in offline **Stack** mini-game (`Space` / click, slicing physics, `Perfect ×N` combo).
- **Non-destructive Repair (`antico repair`):** 4-stage self-heal (Tailscale wake/check, daemon restart, read-only `tailscale serve` check that never clobbers unrelated routes, health verify).
- **Live Streaming & Activity:** authenticated `GET /stream` (MJPEG, `1..=15 fps`), `GET /api/activity` (bounded secret-redacted `audit.jsonl` tail), and read-only `recent_activity` MCP tool.
- **Design Source:** pure monochrome concept board included at [`design/antico_hub_mac_board.png`](design/antico_hub_mac_board.png) and [`design/antico-hub-mac.fig`](design/antico-hub-mac.fig).

## Highlights

- **Single static binary (`antico.exe`):** cross-compiled from macOS via `cargo-xwin` with `+crt-static` (zero `VCRUNTIME140.dll` dependency).
- **Bare-PC Windows installer (`antico-setup.exe`):** pure monochrome B&W installer (dark mode default, light toggle) that embeds both `antico.exe` (zlib-9 compressed) and the official Tailscale amd64 MSI.
- **Full disk & admin control:** native Win32 GDI screen capture (`PerMonitorV2` DPI aware), mouse/keyboard/hotkey injection, clipboard sync, NTFS-safe file ops (junction nofollow, readonly delete), Job-Object process isolation (`KILL_ON_JOB_CLOSE`), and locale-independent networking/services inspection.
- **Always-on keep-awake:** holds `SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED)` on Windows or `caffeinate` on macOS (`prevent_sleep`), disables AC+DC sleep/hibernate/lid-close and NIC power-saving, and sets Modern Standby `CONNECTIVITYINSTANDBY=1` — screen turns off normally while CPU + network stay alive.
- **Auto-update from GitHub Releases:** opt-out toggle in the installer (default **on**) with SHA-256 verification, atomic Windows `.new`/`.old` swap with rollback, and delayed self-restart.
- **Multi-node fleet mode:** manage any number of machines from a single `antico-fleet` MCP entry using `~/.antico/fleet.json` (`fleet_status` + `fleet_call`).

## Tools

`antico` exposes **33 MCP tools** (`32` when `agent_cmd` is not configured):

| Category | Tools |
| :--- | :--- |
| **Core & Jobs** | `peer_handshake`, `remote_exec` (fast/GPU lanes, UTF-8 safe), `wait_job`, `read_job_logs`, `cancel_job`, `list_jobs` |
| **Files** | `remote_file_read`, `remote_file_write` (atomic), `remote_file_edit`, `remote_file_stat`, `remote_file_transfer` (base64 + SHA-256), `fs_ops` (`mkdir`/`move`/`copy`/`delete`), `fs_search` (Unicode name + content grep) |
| **Desktop & GUI** | `capture_screen` (`monitor_id`, resize, JPEG/PNG), `list_monitors`, `mouse_action`, `keyboard_action` (Unicode / press / hotkey), `list_windows`, `window_action`, `clipboard_get`, `clipboard_set` |
| **System & Ops** | `process_list`, `process_kill`, `service_list`, `service_control`, `net_info` (interfaces, Tailscale, listening ports), `power_action`, `open_target`, `toast_notify`, `env_info` (auto-redacts secrets), `recent_activity` (secret-redacted audit tail) |
| **Updates & Agent** | `check_update` (check or apply GitHub release + restart), `delegate_agent_task` (isolated hop=1 `agent_cmd` runner with antico tokens stripped) |

## Build

```bash
# macOS native daemon + hub
cargo build --release

# macOS Hub menu bar app (outputs macos/build/Antico.app)
bash macos/build_app.sh

# Employee status app + Stack mini-game (macOS)
cd desktop-app && cargo build --release

# Windows x64 static-CRT daemon + employee app (from macOS via cargo-xwin)
RUSTFLAGS="-C target-feature=+crt-static" cargo xwin build --release --target x86_64-pc-windows-msvc
cd desktop-app && RUSTFLAGS="-C target-feature=+crt-static" cargo xwin build --release --target x86_64-pc-windows-msvc
```

### Build Bare-PC Windows Installer

1. Download the Tailscale amd64 MSI into `setup/assets/tailscale-amd64.msi`.
2. Build the static-CRT Windows `antico.exe` payload above.
3. Build `antico-setup.exe` (leave `ANTICO_EMBED_*` unset for a clean public build, or pass them privately for an internal rollout):
   ```bash
   cd setup
   ANTICO_UPDATE_REPO="antikohza/antico" \
   cargo xwin build --release --target x86_64-pc-windows-msvc
   ```

### Run Tests

```bash
cargo test
cd desktop-app && cargo test
cd setup && cargo test
```

## Controller MCP Config

**Fleet mode (recommended — `~/.antico/fleet.json` is also managed automatically by `Antico.app`):**

```json
{
  "nodes": {
    "win-gpu": { "peer_url": "https://win-gpu.<tailnet>.ts.net", "token_file": "~/.antico/worker-1.token" },
    "spain-1": { "peer_url": "https://spain-1.<tailnet>.ts.net", "token_file": "~/.antico/spain-1.token" }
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

## Install Scripts (Existing Tailscale)

**macOS (daemon + optional Hub LaunchAgent + `Antico.app` on Desktop):**
```bash
bash install/install_macos.sh --node-id my-mac --tailscale-user "you@example.com" --with-hub
```

**Windows (PowerShell):**
```powershell
.\install_windows.ps1 -NodeId spain-1 -TailscaleUser "you@example.com" -Workspace "pc=C:\" -DisableSleep
```

## Security Model

- **Unique bearer token per node:** constant-time verified, stored `chmod 600` on macOS and locked down via `icacls` on Windows. Hub stores tokens server-side only; browsers never see a token.
- **Loopback + Tailscale only:** daemon binds `127.0.0.1:8765`, hub binds `127.0.0.1:8780` with strict CSP + same-origin checks (blocks cross-origin & `Origin: null`).
- **One-way Tailscale ACLs:** allow only your hub identity to reach tagged remote nodes.
- **Identity allowlist + whois:** case-insensitive `Tailscale-User-Login` check with cached async `tailscale whois` for tagged peers.
- **Audit log & redaction:** JSONL log at `~/.antico/audit.jsonl` (including failed `401`/`403` attempts), with bearer tokens automatically redacted in both logs and `/api/activity`.

## Verify

```bash
antico doctor --peer-url https://spain-1.<tailnet>.ts.net --token-file ~/.antico/spain-1.token
antico repair --json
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
