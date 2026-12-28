# `antico-setup.exe` — Monochrome B&W Minimal Installer (1-Page Rust Note)

> **Target:** Ship the pure black-and-white Light/Dark 3-screen `antico` installer as a **single zero-dependency Rust binary** (`antico-setup.exe`), cross-compiled from this Mac via `cargo-xwin` (`x86_64-pc-windows-msvc`).  
> **Why this variant wins engineering:** One font family (`Geist`), zero shaders, zero textures, zero audio, zero color logic — fastest and cleanest installer to build and maintain.

---

## 1. Verified Baseline & Exact Bundle Size Estimate

Measured locally on this Mac (`rustc 1.100.1`, `cargo-xwin 0.24.2`, no Homebrew LLVM so **pure-Rust crates only**):

- **`antico.exe` raw payload:** `6,307,328 B` (**6.02 MiB**)
- **`antico.exe` + `zlib -9` (`flate2` / `miniz_oxide`):** `2,546,874 B` (**2.43 MiB**, **59.6% saved**, ~50 ms decompress)
- **Zero-DLL fix (`+crt-static`):** The current `antico.exe` dynamically imports **`VCRUNTIME140.dll`**. Build **both** `antico.exe` and `antico-setup.exe` with `-C target-feature=+crt-static` (plus `/OPT:REF`, `/OPT:ICF`) so clean Windows 10/11 laptops need **zero** VC++ Redistributable.
- **`Geist` font (single family):** Full static OFL `.ttf` is ~80–120 KB per weight. Latin-subsetted (`Regular` + `Medium` + `SemiBold`, or 1 variable `.ttf` subset) drops to **~45–75 KB total** *(add ~20–30 KB if you also bundle subsetted `Geist Mono` for `spain-1` / `9f4c ···· a81e` / `72%`, or just use `Geist` with `tabular-nums`)*. *(Note: `Geist` and `pyftsubset` are not installed locally on this Mac yet — install `fonttools` via pip/uv and commit subsetted `.ttf` under `setup/assets/fonts/`.)* Disable `eframe`'s `default_fonts` to reclaim ~350–500 KB.
- **No `tokio` / `reqwest` / `rustls` in setup:** Use `std::thread::spawn` + `mpsc` and a ~25-line raw `std::net::TcpStream` `GET /healthz` probe. Saves **~1.5–2.5 MiB**.

| Component | `winit` + `tiny-skia` + `softbuffer` + `ab_glyph` *(Recommended for RDP/purity)* | `eframe` + `egui` (`glow`, no `default_fonts`) *(Fastest to ship)* |
| :--- | :---: | :---: |
| UI shell (`opt-level="z"`, `lto=true`, `codegen-units=1`, `strip=true`, `panic="abort"`, `+crt-static`) | ~1.8 – 2.3 MiB *(est.)* | ~4.3 – 4.9 MiB *(est.)* |
| Embedded `antico.exe` (`miniz_oxide` zlib-9) | **2.43 MiB** *(exact)* | **2.43 MiB** *(exact)* |
| `Geist` subsetted font(s) + 2-circle mark path | ~0.05 – 0.08 MiB *(est.)* | ~0.05 – 0.08 MiB *(est.)* |
| `flate2` (`rust_backend`) + `sha2` + `serde_json` + `windows-sys` | ~0.10 – 0.15 MiB *(est.)* | ~0.10 – 0.15 MiB *(est.)* |
| **Total single `antico-setup.exe`** | **~4.4 – 5.0 MiB** | **~6.9 – 7.6 MiB** |

*(Optional: swapping `miniz_oxide` for pure-Rust `lzma-rs` shaves another **~0.54 MiB** → `1.89 MiB` payload, ~3.8–4.4 MiB `tiny-skia` / ~6.3–7.0 MiB `egui`.)*

---

## 2. `eframe`/`egui` vs `tiny-skia` — LOC, Build Time & Verdict

Because this UI is strictly **3 flat screens** (1 text input, 1 folder row, 1 toggle, 2 buttons, 1 progress bar, 1 keycard, 1 theme toggle), hand-rolling widgets in `tiny-skia` is unusually cheap.

| Metric | `winit` + `tiny-skia` + `softbuffer` + `ab_glyph` | `eframe` + `egui` (`glow`) |
| :--- | :--- | :--- |
| **Rendering quality** | **100% crisp anti-aliased CPU vectors**, razor-thin `1px`/`2px` hairlines & interlocking circles at any DPI | Very good; minor subpixel differences vs CPU rasterizer |
| **RDP / Hyper-V / old iGPU** | **Guaranteed boot everywhere** (zero OpenGL driver needed) | Needs OpenGL 2.0+; software RDP / stripped VMs can fail to init |
| **Est. custom Rust LOC** | **~950 – 1,250 LOC** (+~350 LOC minimal hit-test/focus/text input/clipboard) | **~650 – 850 LOC** (built-in input, layout, clipboard, DPI) |
| **Clean release build (`cargo-xwin`, LTO)** | **~25 – 45 s** *(tiny dep tree)* | **~60 – 110 s** *(larger dep graph)* |
| **Build effort** | **~1.5 – 2.0 days** | **~1.0 day** |

**Pick:**
- Choose **`tiny-skia` + `softbuffer`** if employee laptops include headless/RDP boxes, VMs, or you want the leanest **~4.5 MiB** museum-grade vector binary.
- Choose **`eframe`/`egui` (`glow`)** if you want the fastest **1-day** build on normal physical Windows 10/11 laptops (add a `--cli` fallback if GL context creation fails).

---

## 3. Auto-Detect OS Light/Dark Mode + Manual Toggle

Initialize `theme` on startup from the OS, then let the top-right `☀`/`☾` button override it in-memory (pure B&W tokens from the spec — zero color pixels):

- **Light:** bg `#FAFAFA` · surface `#FFFFFF` · ink `#0A0A0A` · muted `#525252` · subtle `#666666` · border `#E5E5E5` · strong `#D4D4D4` · chip `#F4F4F4`
- **Dark:** bg `#0A0A0A` · surface `#141414` · ink `#FAFAFA` · muted `#A3A3A3` · subtle `#8A8A8A` · border `#262626` · strong `#3D3D3D` · chip `#1A1A1A`

| OS | Native Lookup (zero extra crates) | Value Mapping |
| :--- | :--- | :--- |
| **Windows** | `windows-sys` `RegGetValueW` on `HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize` → value `AppsUseLightTheme` (`REG_DWORD`) | `0` → Dark · `1` (or missing) → Light |
| **macOS** *(dev/preview)* | `defaults read -g AppleInterfaceStyle` (or `CFPreferencesCopyAppValue`) | `"Dark"` → Dark · missing / non-`"Dark"` → Light |

*(Optional bonus: `SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION)` to snap the 2-circle mark animation immediately when reduced motion is enabled.)*

---

## 4. 1-Click Architecture: 3 UI Screens → Real Backend Calls

GUI thread stays non-blocking (`std::sync::mpsc::Receiver<ProgressEvent>`). Every external command runs with **`CREATE_NO_WINDOW` (`0x08000000`)** so zero black console windows flash. Match final UI copy to `design/MONO_COPY_AND_SPEC.md`.

| UI Screen | Visible User Controls / Lines | Real Backend Execution (`src/installer.rs`) |
| :--- | :--- | :--- |
| **01 — Setup** *(click 1: `Set it up`)* | • Laptop name (`spain-1`)<br>• Folders I can open (`work`, `exports`, `+ Pick another folder`)<br>• Toggle: `Keep it awake when plugged in`<br>• Toggle: `Only let my boss connect`<br>• Theme toggle (`sun`/`moon`) | • Pre-fill laptop name from hostname (lowercased, sanitized).<br>• Native folder picker (`rfd` or Win32 `IFileOpenDialog` / `SHBrowseForFolderW`) appends `--workspace alias=path`.<br>• `Only let my boss connect` passes configured `--tailscale-user <email>` (omit/relax only if toggled off).<br>• Validate non-empty name & spawn worker thread. *(Optional `--silent` CLI flag reuses the exact same `installer.rs`.)* |
| **02 — Working** *(4 human lines + `2px` bar + `Cancel`)* | 1. `Unpacking the app`<br>2. `Locking your stuff`<br>3. `Connecting the private line`<br>4. `Double-checking everything` | 1. Decompress embedded `antico.exe.zlib` → `%LOCALAPPDATA%\antico\antico.exe`; verify compile-time `SHA-256`.<br>2. Detect MagicDNS URL via `tailscale status --json` (or prompt if missing/offline); if `%USERPROFILE%\.antico\config.json` missing, run `antico.exe init --node-id <name> --peer-url <url> --port 8765 [--workspace alias=path]... [--tailscale-user ...]`. Explicitly run `icacls %USERPROFILE%\.antico\token /inheritance:r /grant:r %USERNAME%:(F)` *(re-locks even pre-existing token files; `init` also calls `lock_down_secret_file`)*.<br>3. Run `tailscale serve --bg http://127.0.0.1:8765` (loopback-only HTTPS MagicDNS; no public firewall rule).<br>4. Stop any running `AnticoDaemon` / `antico.exe`, register `AnticoDaemon` Scheduled Task XML via `schtasks.exe /Create /TN AnticoDaemon /XML <tmp> /F` (keep `LogonType=InteractiveToken` so Win32 GDI screenshots work!), start it, poll raw `TcpStream` `GET http://127.0.0.1:8765/healthz` until `200 OK` + `"status":"ok"` *(direct loopback without `X-Forwarded-For` needs no auth header — verified in `src/server.rs`)*. If AC-awake toggle is ON, run `powercfg /change standby-timeout-ac 0`. `Cancel` sets an `AtomicBool` checked between steps and rolls back partial `AnticoDaemon` task if needed. |
| **03 — Done** *(click 2: `Done`)* | • Keycard (`spain-1`, `● Ready`, masked `Secret code` + `Show`)<br>• `Copy secret code`<br>• `Copy link`<br>• `Open live view`<br>• `Done` | • Read `%USERPROFILE%\.antico\token` in-memory (masked by default; `Show` toggles plain text).<br>• Clipboard (`OpenClipboard`/`SetClipboardData` via `windows-sys`): raw token or `https://<node>.<tailnet>.ts.net` (or full MCP JSON snippet if needed).<br>• `Open live view` → `ShellExecuteW("open", "<peer_url>/ui")`.<br>• `Done` → exit `0`. |

### Error & Recovery Mapping (Inline Monochrome Card, Zero Jargon)
- `tailscale` missing or logged out → friendly offline prompt + retry button (no half-broken state).
- `icacls` / `schtasks` access denied → offer one-click retry or show clear permission hint.
- `/healthz` timeout after ~10 s → keep window open, show `Retry` and a quiet expandable details line for logs.

---

## 5. Build Layout & Commands (from macOS)

Keep `setup/` as a separate sibling crate so `antico.exe` never pulls in GUI dependencies:

```text
antico/setup/
├── Cargo.toml            # flate2 (rust_backend), sha2, serde_json, windows-sys + (tiny-skia/winit/softbuffer OR eframe glow)
├── .cargo/config.toml    # [target.x86_64-pc-windows-msvc] rustflags = ["-C","target-feature=+crt-static","-C","link-arg=/OPT:REF","-C","link-arg=/OPT:ICF"]
├── build.rs              # zlib-9 compresses ../target/.../antico.exe -> OUT_DIR/antico.exe.zlib + SHA256 const
├── assets/fonts/         # Latin-subsetted Geist (.ttf, ~45-75 KB)
└── src/{main,theme,installer,ui}.rs
```

```bash
# 1. Build zero-DLL daemon payload (fix VCRUNTIME140.dll!)
RUSTFLAGS="-C target-feature=+crt-static" \
  cargo xwin build --release --target x86_64-pc-windows-msvc

# 2. Build standalone B&W installer embedding compressed antico.exe
cargo xwin build --manifest-path setup/Cargo.toml --release --target x86_64-pc-windows-msvc
```

*(Note: Add `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` in `setup/src/main.rs`. Plan for SmartScreen warning on unsigned internal droppers until code-signed.)*
