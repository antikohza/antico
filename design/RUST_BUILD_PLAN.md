# `antico-setup.exe` — Pure-Rust Zero-Dependency Build Plan

> **Goal:** Ship a **single standalone `antico-setup.exe`** (embedding `antico.exe` via `include_bytes!`), cross-compiled straight from macOS via `cargo-xwin` (`x86_64-pc-windows-msvc`), replacing `install/install_windows.ps1` with one of the 4 bespoke installer concepts (`CARTRIDGE`, `FLIGHT DECK`, `PRESS`, `FORGE`).

---

## 1. TL;DR Verdict

- **Best overall stack:** **`eframe` + `egui` (`glow` backend, `default_fonts` disabled) + `flate2`/`miniz_oxide` + `std::thread`/`TcpStream`** (no `tokio`, no `reqwest`, no `openssl`, no C crates).
  - **Final single-`.exe` size (with `antico.exe` zlib-compressed + fonts + stripped + LTO):** **~7.6 – 8.5 MiB** (`~7.1 – 7.9 MiB` with `lzma-rs`).
  - **Wait — RDP / VM / ancient-GPU caveat:** Windows laptops running over basic RDP or missing OpenGL 2.0+ drivers can fail to init `glow`. If you need guaranteed 100% boot on *every* stripped Windows box/VM, swap to **`winit` + `tiny-skia` + `softbuffer` + `ab_glyph`/`fontdue`** (**~4.0 – 5.0 MiB total!**), at the cost of writing your own retained-mode widgets/hit-testing (~+400–600 LOC, zero WebGL/shader).
- **Recommended concept to actually build first:** **`PRESS` (Concept C)** if you want maximum visual originality per hour of Rust engineering (**~2.0 days**, crisp vector geometry + rotated stamp physics + tear-off perforation, looks stunning on CPU or GPU), **OR `CARTRIDGE` (Concept A)** if you want the strongest hardware toy feel (**~2.5 days**, trivial vector/CRT scanline pass). **`FLIGHT DECK`** is **~3.5 days** (Bézier patch cables + radar sweep) and **`FORGE`** is **~4.0–5.0 days** (isometric layer-snap animation + stat bars).
- **Hard constraint found during audit:** The currently built `antico.exe` dynamically imports **`VCRUNTIME140.dll`**. Add `-C target-feature=+crt-static` for both `antico-setup.exe` **and** `antico.exe` so neither requires the VC++ Redistributable on clean Windows 10/11 machines.

---

## 2. Verified Baseline Measurements (Local Machine Audit)

Measured directly on this Mac on `2026-12-29`:

| Item | Verified Value | Implication |
| :--- | :--- | :--- |
| Host Rust toolchain | `rustc 1.100.1 (20ddd0171 2026-11-25)` | Modern MSVC target support works out of the box |
| Cross-compiler | `cargo-xwin 0.24.2`, target `x86_64-pc-windows-msvc` | SDK already cached at `~/Library/Caches/cargo-xwin/xwin` |
| Host LLVM/Clang | **Not installed via Homebrew** (`clang-cl` symlinked to Apple clang; `~/.cargo/bin/lld-link` present) | **Pure-Rust crate graph is mandatory** to avoid `cc` / `clang-cl` C-compilation failures |
| `antico.exe` raw size | `6,307,328 bytes` (**6.02 MiB**) | Already built with `opt-level="z"`, `lto="thin"`, `codegen-units=1`, `strip=true` |
| `antico.exe` + `zlib -9` | `2,546,874 bytes` (**2.43 MiB**, **59.6% saved**) | `flate2` + `miniz_oxide` (pure Rust, ~40–80 KB code) |
| `antico.exe` + `bz2 -9` | `2,513,185 bytes` (**2.40 MiB**, **60.2% saved**) | Minimal gain over zlib; not worth extra dep |
| `antico.exe` + `lzma -6` | `1,983,652 bytes` (**1.89 MiB**, **68.6% saved**) | Saves an extra **550 KB** over zlib (`-9e` only saves 1.8 KB more) |
| `antico.exe` PE imports | `VCRUNTIME140.dll`, `api-ms-win-crt-*.dll`, `KERNEL32`, `combase`, `shell32`, `oleaut32`, `ntdll`, `advapi32`, `ws2_32`, `bcrypt`, `bcryptprimitives`, `gdi32`, `powrprof`, `user32`, `psapi`, `pdh` | **Action:** enable `+crt-static` to eliminate `VCRUNTIME140.dll` dependency |
| Local fonts on macOS | None of `Silkscreen`, `Monaspace Krypton`, `Bricolage Grotesque`, `Syne`, `Geist Pixel`, `Space Grotesk`, `Space Mono`, `IBM Plex Mono` exist in `/Library/Fonts` or `~/Library/Fonts` | Bundle `.ttf`/`.otf` files directly in `antico-setup/assets/fonts/` (Latin-subsetted!) |

> **Installer functional scope** (derived from `install/install_windows.ps1`): extract `antico.exe` to `%LOCALAPPDATA%\antico\antico.exe` (SHA-256 verified) → optional `tailscale up --authkey=...` → detect MagicDNS via `tailscale status --json` → run `antico.exe init` → lock `%USERPROFILE%\.antico\token` ACL with `icacls` → run `tailscale serve --bg http://127.0.0.1:<port>` → register & start `AnticoDaemon` Scheduled Task (`InteractiveToken`, required for Win32 GDI screenshots) → probe `http://127.0.0.1:<port>/healthz` → optional `powercfg /change standby-timeout-ac 0` → one-click copy (`TOKEN`, `MCP JSON`, `FLEET JSON`, open `/ui`).

---

## 3. GUI Framework Evaluation Matrix

All binary overheads below are **UI framework + windowing only** (release, `opt-level="z"`, `lto=true`, `codegen-units=1`, `strip=true`, `panic="abort"`), *before* adding `antico.exe` payload and custom fonts.

| Stack | Est. Shell Size (LTO+strip) | Zero-Dep Single `.exe`? | Cross-Compile Risk (macOS → MSVC) | Custom Vector / Animation / Shaders | Old Laptop / RDP / VM Safety | Verdict |
| :--- | :---: | :---: | :---: | :--- | :--- | :--- |
| **`eframe` / `egui` (`glow`)** | **~4.8 – 5.8 MiB** (`~4.3–5.3` w/o `default_fonts`) | **YES** | **Low** (pure Rust + Win32/OpenGL system libs) | **Excellent.** `egui::Painter` handles clipped paths, Bézier cables, rotated quads, custom CRT scanlines via `egui_glow` GLSL callback or cheap CPU line overlay, built-in spring/anim helpers | **Medium** (needs OpenGL 2.0+; software-only RDP may fail unless ANGLE/WARP or fallback) | **Best primary choice** for speed-to-ship + rich tactile UI |
| **`eframe` / `egui` (`wgpu`)** | **~10.5 – 12.5 MiB** | **YES** | **Low–Med** (huge dep graph: `naga`, `wgpu-hal`, DX12/Vulkan loaders) | **Best-in-class.** Native WGSL shaders, DX12/Vulkan, zero-cost post-fx (CRT curvature, phosphor bloom, heat shimmer) | **High** (DX12 + WARP software adapter built into Windows 10/11) | Overkill for a utility installer; doubles shell size (+6 MB) and compile time |
| **`iced` (`tiny-skia`)** | **~5.5 – 7.5 MiB** | **YES** | **Low** (pure Rust) | **Good.** `canvas` widget + clean Elm architecture; weaker than `egui` for drag-physics cables, rotated stamp overlays, and custom CRT post-fx | **Highest** (pure CPU rasterization; works everywhere including headless/RDP/VMs) | Clean alternative if you prefer Elm architecture over immediate-mode |
| **`iced` (`wgpu`)** | **~11.5 – 15.0 MiB** | **YES** | **Low–Med** | **Great.** Canvas + custom WGSL shader primitive | **High** (DX12 + WARP) | Too heavy for a 2-screen installer |
| **`winit` + `tiny-skia` + `softbuffer` + `ab_glyph`** | **~1.6 – 2.4 MiB** | **YES** | **Lowest** (tiny dep tree, blazing compile) | **Good for 2D vector art**, high manual effort (you hand-roll hit-testing, text input, focus, clipboard, DPI scaling) | **Highest** (zero GPU driver requirements; rock-solid on every Windows 10/11 box) | **Best ultra-lean / guaranteed-boot option** — especially strong for `PRESS` or `CARTRIDGE` |
| **`winit` + `vello` + `wgpu`** | **~8.5 – 12.0 MiB** | **YES** | **Medium** (bleeding-edge API churn + WGSL compute shader requirements) | **Extreme** (AAA vector fidelity & rotation) | **Medium–Low** (compute shaders require newer DX12/Vulkan feature levels; fails on old iGPUs) | Wrong fit for a fleet onboarding installer |
| **`tauri v2` (WebView2)** | **~3.5 – 6.0 MiB** (online) / **+127 MiB** (offline) | **NO** (depends on Edge WebView2 runtime; `offlineInstaller` balloons to **~135+ MiB**) | **High** (Node build step + bundler quirks + WiX/NSIS for installer) | **Unmatched** (full HTML/CSS/SVG/Canvas/WebGL/Web Audio directly from OpenPencil specs!) | **High** on Win11 (preinstalled); **Breaks offline** on stripped Win10 LTSC | **Fails zero-dep requirement** unless you explicitly accept downloading WebView2 or shipping a ~135 MiB exe |

### Why Tauri Is Out (Honest Trade-off)
Tauri would make all 4 concepts *effortless* visually (literal SVG imports, CSS `@keyframes`, Web Audio API, crisp subpixel font rendering). However:
1. `downloadBootstrapper` (~0 MB added) requires live internet on the target laptop — fails true zero-dep offline deployment.
2. `embedBootstrapper` (+1.8 MB) still requires internet to download the runtime.
3. `offlineInstaller` (+127 MB) or `fixedVersion` (+180 MB) destroys single-binary portability (a 135 MB installer for a 6 MB tool!).
4. Windows 10 LTSC / clean enterprise images may lack WebView2.

**Use Tauri only if** the Master explicitly relaxes zero-dep to "Win11 + online bootstrapper OK". Otherwise stay pure Rust.

---

## 4. Payload Embedding & Compression Strategy

Embedding `antico.exe` directly via `include_bytes!` produces a true 1-file dropper, and **compressing it in `build.rs`** slashes distribution size by **60–69%** with negligible decompression time (<120 ms on first click).

| Payload Mode | Embedded Bytes | Decompressor Crate | Pure Rust? | Added Code Size | Cross-Compile Risk |
| :--- | :---: | :--- | :---: | :---: | :---: |
| Uncompressed (`include_bytes!`) | **6.02 MiB** (exact) | None | Yes | 0 KB | None |
| **Deflate / Zlib (`flate2` + `miniz_oxide`)** ✅ | **2.43 MiB** (exact) | `miniz_oxide` (via `flate2` `default-features = false`, `features = ["rust_backend"]`) | **Yes** | **~40–80 KB** | **Zero** |
| **LZMA (`lzma-rs`)** | **1.89 MiB** (exact) | `lzma-rs` | **Yes** | ~80–120 KB | **Zero** (note: verify decompress speed, ~150–300 ms) |
| Zstd pure-Rust (`ruzstd`) | ~2.1–2.3 MiB (est.) | `ruzstd` | Yes | ~150–300 KB | Low (decoder-only in `ruzstd`; compress with host tool in `build.rs`, which isn't installed here yet) |
| Zstd C (`zstd` / `zstd-sys`) | ~2.1–2.3 MiB (est.) | `libzstd` C via `cc` | **NO** | ~250–500 KB | **HIGH on this Mac** (no Homebrew LLVM; Apple clang symlinked as `clang-cl`) |

**Recommendation:** Use **`flate2` (`rust_backend` / `miniz_oxide`)** by default — zero C, instant 50 ms decompression, already verified `2.43 MiB` payload. Switch to **`lzma-rs`** only if shaving another `~500 KB` matters. Also embed a compile-time `SHA-256` constant (using `sha2`, zero C) so Screen 02 (`SHA256 OK`) performs **real byte verification**, not theater.

### Drop `tokio` + `reqwest` from `antico-setup.exe`!
Do **not** depend on `antico` as a library crate or pull in `tokio`/`reqwest`/`rustls` just to check `http://127.0.0.1:8765/healthz`.
- Use **`std::thread::spawn` + `std::sync::mpsc`** for background install steps (copy, `tailscale`, `antico init`, `icacls`, `schtasks`, `/healthz`, `powercfg`).
- Probe `http://127.0.0.1:<port>/healthz` with a **~25-line raw `std::net::TcpStream` HTTP/1.1 `GET`**.
- **Saves ~1.5–2.5 MiB** and eliminates hundreds of transitive crates!

---

## 5. Cross-Compile Risk Audit (macOS → `x86_64-pc-windows-msvc`)

| Subsystem | Crate / Approach | Risk | Notes & Mitigation |
| :--- | :--- | :---: | :--- |
| **Compression** | `flate2` (`rust_backend`) or `lzma-rs` | **Low** | Pure Rust. **Avoid `zstd-sys` / `zlib-ng` / `bzip2-sys`.** |
| **TLS / Network** | None (raw `std::net::TcpStream` to `127.0.0.1`) | **Low** | Zero OpenSSL / zero `ring` / zero `aws-lc-sys`! (`antico.exe` itself already uses `rustls-tls`.) |
| **Process / Clipboard / Browser** | `std::process::Command` + `CREATE_NO_WINDOW` (`0x08000000`), `arboard` or Win32 `OpenClipboard`, `ShellExecuteW` (`open` URL) | **Low** | Use `windows-sys` (already proven compiling cleanly via `cargo-xwin` in `antico`!) instead of PowerShell wrappers where possible. |
| **Scheduled Task & ACL** | `schtasks.exe /Create /XML` + `icacls.exe` invoked with `CREATE_NO_WINDOW` (silent, zero flashing console!) | **Low** | Zero dependency, matches `install_windows.ps1` semantics exactly (keep `InteractiveToken` so Win32 GDI `capture_screen` works!). |
| **Fonts (embedded)** | `include_bytes!` Latin-subsetted `.ttf`/`.otf` (`fonttools pyftsubset`) | **Low** | Full TTF fonts range 80–350 KB each; **Latin-only subsetted** fonts shrink to **18–75 KB each** (~60–180 KB total per concept). Disable `eframe`'s `default_fonts` to reclaim ~350–500 KB! Note: OpenPencil fonts aren't installed in `/Library/Fonts`, so source official OFL `.ttf` files (Google Fonts / Monaspace / Geist Pixel) into `assets/fonts/`. |
| **Optional Audio** | `rodio` + `cpal` behind `#[cfg(feature = "audio")]` (off by default or opt-in) | **Low–Med** | On Windows, `cpal` uses **WASAPI** via `windows` crate (pure Rust, no C deps, links `ole32`/`mmdevapi` provided by `xwin` SDK). **Pro tip:** skip `symphonia`/`hound`/embedded WAVs completely — write a **60-line procedural synth `rodio::Source`** (square blip for `CARTRIDGE`, sine ping for `FLIGHT DECK`, filtered noise thud for `PRESS` stamp, chord rise for `FORGE`). Adds ~0.3–0.6 MiB with `default-features = false`; `0 KB` when disabled! |
| **Win32 App Icon & Metadata** | `winresource` in `build.rs` (only when `CARGO_CFG_WINDOWS` is set) | **Low** | Requires zero C compiler? Wait — check `llvm-rc` / `windres` availability! If missing on macOS without brew LLVM, `winresource` falls back to failing `rc.exe`. Test first, or install `brew install llvm` / embed icon using a pure-Rust resource patcher (`embed-resource` isn't pure Rust either). |
| **Console Window** | `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` | **Low** | Prevents a black cmd.exe window popping up behind the GUI installer. |
| **C Runtime (CRT)** | `rustflags = ["-C", "target-feature=+crt-static", "-C", "link-arg=/OPT:REF", "-C", "link-arg=/OPT:ICF"]` | **Low** | Eliminates `VCRUNTIME140.dll` import — true zero-dependency execution on clean Windows 10/11. |
| **SmartScreen / AV** | Unsigned `.exe` that drops & executes another `.exe` from `%LOCALAPPDATA%` | **Operational** | Standard reality for internal unsigned droppers: Defender/SmartScreen may warn on first run until signed (OV/EV cert or Azure Trusted Signing) or whitelisted. Not a compile risk, just plan for it on employee laptops. |
| **OpenGL Fallback (`glow`)** | `eframe` `glow` backend requires OpenGL 2.0+ | **Medium** | Works on virtually all physical laptops (Intel/AMD/NVIDIA), **can fail inside RDP or stripped Hyper-V VMs** without GPU passthrough. Mitigation: either ship `winit` + `tiny-skia` or detect context creation error and fall back to a clean `--cli` / Win32 native fallback mode! |

---

## 6. Final Single-`.exe` Size Estimates (All 4 Concepts)

Assumptions: `opt-level="z"`, `lto=true`, `codegen-units=1`, `strip=true`, `panic="abort"`, `+crt-static`, `eframe` `default_fonts` **disabled**, Latin-subsetted fonts, procedural audio **off** (add **`+0.4–0.6 MiB`** if `--features audio` is enabled).

### Stack A: `eframe` + `egui` (`glow` backend) — Recommended balanced stack
*(Shell baseline w/o default fonts: ~4.3 – 4.9 MiB)*

| Concept | Embedded Fonts (Subsetted) | Art / Procedural Rendering | Raw `antico.exe` (6.02 MiB) | With `miniz_oxide` (2.43 MiB) | With `lzma-rs` (1.89 MiB) |
| :--- | :--- | :--- | :---: | :---: | :---: |
| **A — `CARTRIDGE`** | `Silkscreen` + `Space Mono` (~55 KB) | Pure `Painter` rects + CRT scanlines + barcode matrix (~10 KB SVG/data) | ~10.6 – 11.2 MiB | **~7.0 – 7.6 MiB** | **~6.5 – 7.1 MiB** |
| **B — `FLIGHT DECK`** | `Monaspace Krypton` + `Space Grotesk` + `Space Mono` (~140 KB) | Procedural radar rings/sweep + Bézier jumper cables + annunciator lamps (~15 KB) | ~10.8 – 11.5 MiB | **~7.2 – 7.9 MiB** | **~6.7 – 7.4 MiB** |
| **C — `PRESS`** | `Bricolage Grotesque` (or `Syne`) + `Space Grotesk` + `Space Mono` (~120 KB) | Swiss rules + scissor perforation + rotated stamp bitmap/paths (~45 KB) | ~10.7 – 11.4 MiB | **~7.1 – 7.8 MiB** | **~6.6 – 7.3 MiB** |
| **D — `FORGE`** | `Geist Pixel` + `Space Grotesk` + `Space Mono` (~100 KB) | Pre-parsed isometric SVG polygon layers (or 4× baked PNG sprites w/ `image` crate) (~40–250 KB) | ~10.9 – 11.8 MiB | **~7.3 – 8.2 MiB** | **~6.8 – 7.7 MiB** |

*(Note: If you accidentally leave `eframe` on default `wgpu` backend, add **+6.0 to +7.5 MiB** to every row above → ~13.5–15.5 MiB compressed.)*

### Stack B: `winit` + `tiny-skia` + `softbuffer` + `ab_glyph` — Ultra-lean CPU-everywhere stack
*(Shell baseline: ~1.8 – 2.3 MiB)*

| Concept | With `miniz_oxide` (2.43 MiB) | With `lzma-rs` (1.89 MiB) | Notes |
| :--- | :---: | :---: | :--- |
| **A — `CARTRIDGE`** | **~4.3 – 4.9 MiB** | **~3.8 – 4.4 MiB** | Tiny, instant launch, zero GPU driver failures |
| **B — `FLIGHT DECK`** | **~4.5 – 5.1 MiB** | **~4.0 – 4.6 MiB** | Crisp anti-aliased radar & cables via `tiny-skia` |
| **C — `PRESS`** | **~4.4 – 5.0 MiB** | **~3.9 – 4.5 MiB** | Best match for `tiny-skia` — print-sharp 2D vector art! |
| **D — `FORGE`** | **~4.6 – 5.5 MiB** | **~4.1 – 5.0 MiB** | Fast with pre-rasterized/polygon isometric tower layers |

### Stack C: Reference — `tauri v2` (WebView2)
- `downloadBootstrapper` (online only, **NOT zero-dep**): ~10 – 13 MiB
- `offlineInstaller` (true offline): **~135 – 145 MiB**

---

## 7. Concept Ratings & Engineering Effort (for Master Selection)

Rated for a **pure-Rust `eframe` (`glow`) single binary** (exact visual craft + motion polish + code effort):

| Concept | Visual Fidelity in Rust | Animation Richness | Engineering Effort | Est. Custom Rust LOC | Best Technical Trick |
| :--- | :---: | :---: | :---: | :---: | :--- |
| **C — `PRESS`** *(Swiss Risograph Boarding Pass)* | **9.8 / 10** | **8.5 / 10** | **~2.0 days** (Lowest) | ~1,100 – 1,400 | Clean 1px Swiss rules, `✂` perforation tear-off (`clip_rect` slide), rotated `COMMISSIONED` rubber stamp via `egui::Mesh` textured quad or baked alpha-mask PNG + micro-screen-shake! Zero dark-UI cliché, razor-sharp typography. |
| **A — `CARTRIDGE`** *(1989 Handheld ROM Loader)* | **9.5 / 10** | **9.2 / 10** | **~2.5 days** (Low–Med) | ~1,300 – 1,650 | Beveled putty-ivory panels, tactile dip-switch toggles, spring-physics cartridge seat thunk, phosphor block-progress matrix, cheap horizontal scanline overlay (`Painter::hline` every 3px at low alpha), popped-out barcode keycard. |
| **B — `FLIGHT DECK`** *(ATC Radar & Eurorack Patchbay)* | **9.2 / 10** | **9.5 / 10** | **~3.5 days** (Med–High) | ~1,700 – 2,200 | Live radar sweep cone (`Mesh` triangle fan) synced to real `/healthz` RTT (`214 ms`), interactive drag-drop cubic Bézier jumper cables (`CubicBezierShape` with sag physics), annunciator lamp self-test, guarded flip-up red safety cover. |
| **D — `FORGE`** *(Isometric Mecha Server-Tower)* | **9.0 / 10** | **9.5 / 10** | **~4.0 – 5.0 days** (Highest) | ~2,000 – 2,600 | Best option: export `isometric_core.svg` into **5 separate transparent PNG/polygon tower layers** (Chassis, Key Core, ACL Shield, WG Antenna, Ignition) and snap each layer downward with spring ease per real install step! Avoid runtime SVG parsing (`resvg` adds ~0.8–1.2 MiB); use pre-baked layer assets or hardcoded polygon coords. |

> **Bonus — Reduced Motion:** Every concept reads `SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION)` on startup (plus a tiny mute/motion toggle) to snap transitions cleanly when the user prefers reduced motion.

---

## 8. Recommended Ship Architecture (`antico-setup`)

Create a **separate sibling binary crate** (or workspace member) at `/Users/kohza/Documents/Antimatter/antico/setup/` so `antico.exe` stays lean and never inherits GUI crates:

```text
antico/
├── Cargo.toml                 # existing daemon (add +crt-static to Windows builds!)
└── setup/                     # NEW pure-Rust GUI installer crate
    ├── Cargo.toml             # eframe (glow, no default_fonts), flate2 (rust_backend), sha2, windows-sys
    ├── .cargo/config.toml     # +crt-static, /OPT:REF, /OPT:ICF
    ├── build.rs               # compresses ../target/x86_64-pc-windows-msvc/release/antico.exe -> OUT_DIR/antico.exe.zlib + emits SHA256 const
    ├── assets/fonts/          # Latin-subsetted .ttf files (~60-140 KB total)
    └── src/
        ├── main.rs            # #![windows_subsystem = "windows"], eframe launch, theme & font setup
        ├── installer.rs       # worker thread: extract, verify SHA-256, tailscale, antico init, icacls, schtasks, TcpStream /healthz, powercfg
        ├── synth.rs           # optional (#[cfg(feature = "audio")]) 60-line procedural rodio sound effects
        └── ui.rs              # chosen concept renderer (PRESS / CARTRIDGE / FLIGHT DECK / FORGE)
```

### Recommended `Cargo.toml` Profile & `.cargo/config.toml`

```toml
# setup/Cargo.toml
[dependencies]
eframe = { version = "0.31", default-features = false, features = ["glow", "accesskit"] }
flate2 = { version = "1", default-features = false, features = ["rust_backend"] }
sha2 = "0.10"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
rodio = { version = "0.20", default-features = false, optional = true }

[target.'cfg(windows)'.dependencies]
windows-sys = { version = "0.59", features = [
    "Win32_Foundation",
    "Win32_System_DataExchange",
    "Win32_System_Memory",
    "Win32_UI_Shell",
    "Win32_UI_WindowsAndMessaging",
] }

[features]
default = []
audio = ["dep:rodio"]

[profile.release]
opt-level = "z"
lto = true
codegen-units = 1
strip = true
panic = "abort"
```

```toml
# setup/.cargo/config.toml
[target.x86_64-pc-windows-msvc]
rustflags = [
    "-C", "target-feature=+crt-static",
    "-C", "link-arg=/OPT:REF",
    "-C", "link-arg=/OPT:ICF",
]
```

*(Note: verify exact `eframe` latest compatible minor version against `rustc 1.100.1` and drop `accesskit` if you don't need it to trim another ~200 KB.)*

### Build Command (from macOS)

```bash
# 1. Build daemon payload (static CRT recommended!)
RUSTFLAGS="-C target-feature=+crt-static" \
  cargo xwin build --release --target x86_64-pc-windows-msvc

# 2. Build standalone GUI installer embedding compressed antico.exe
cargo xwin build --manifest-path setup/Cargo.toml --release --target x86_64-pc-windows-msvc
# Optional with procedural synth audio:
# cargo xwin build --manifest-path setup/Cargo.toml --release --target x86_64-pc-windows-msvc --features audio
```

### Concrete Decision Path
1. **Master picks 1 concept** from the 4 visual boards (`PRESS` fastest & boldest print craft, `CARTRIDGE` strongest hardware toy, `FLIGHT DECK` coolest live radar/patchbay, `FORGE` best RPG builder feel).
2. **Default stack:** `eframe` + `glow` + `miniz_oxide` (~7.0–8.2 MiB single `.exe`) — unless stripped RDP/VM compatibility is a hard requirement, in which case build on `winit` + `tiny-skia` + `softbuffer` (~4.3–5.5 MiB).
3. **Also fix `antico.exe` itself** with `+crt-static` so the dropped daemon has zero `VCRUNTIME140.dll` dependency on clean Windows laptops.
4. **Skip `zstd-sys` and `reqwest`/`tokio`** in `antico-setup.exe`; test a silent CLI mode (`antico-setup.exe --silent --node-id ...`) for scripted fleet rollouts using the exact same `installer.rs` engine.
