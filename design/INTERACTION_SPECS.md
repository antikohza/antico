# `antico` Installer — Interaction, Game-Feel & Audio Specifications

Implementation-ready interaction design for all four `antico-setup.exe` installer concepts (`CARTRIDGE`, `FLIGHT DECK`, `PRESS`, `FORGE`). Designed to ship inside a **single zero-dependency pure-Rust binary** (`egui` / `iced` / `wgpu`) cross-compiled from macOS to Windows MSVC (`x86_64-pc-windows-msvc`), with zero bundled media assets, 100% keyboard parity, and crisp `reduced_motion` fallbacks.

---

## 0. Shared Pure-Rust Foundation

### 0.1 Real Install Pipeline State Machine (Shared Across All 4 Concepts)

All four concepts are tactile frontends over the exact same async state machine mirroring `install/install_windows.ps1`:

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InstallStage {
    Idle,           // User configuring parameters / arming hardware
    PreFlight,      // Detect tailscale CLI, MagicDNS DNSName, port 8765 free, existing config
    VerifyBinary,   // Unpack embedded antico.exe -> %LOCALAPPDATA%\antico\antico.exe + SHA-256 check
    InitConfig,     // `antico init` -> config.json + 64-hex bearer token (skipped if existing config)
    LockAcl,        // icacls token /inheritance:r + /grant:r %USERNAME%:(F)
    ExposeTls,      // `tailscale serve --bg http://127.0.0.1:<port>` (optional authkey join first)
    RegisterDaemon, // Register & start Scheduled Task `AnticoDaemon` (InteractiveToken)
    HealthProbe,    // GET http://127.0.0.1:<port>/healthz (+ optional powercfg AC sleep lock)
    Complete,       // Token masked (`9f4c••••a81e`), copy actions & /ui launcher armed
    Failed(ErrorKind),
}
```

| Stage | Real Backend Work | Simulated/Live Metric Shown |
|---|---|---|
| `PreFlight` | `tailscale status --json`, TCP bind check `127.0.0.1:8765`, config existence check | Tailscale IP (`100.x.y.z`), DNSName, port status |
| `VerifyBinary` | Extract `include_bytes!("antico.exe")`, compute SHA-256 | Hex digest prefix (`a39f…`), byte size (`6.0 MB`) |
| `InitConfig` | Spawn `antico init` with flags (`-NodeId`, `-TailscaleUser`, `-Workspace`, `-AllowTaggedPeers`, `-AllowArbitraryPaths`) | Masked token preview, config path, `30 TOOLS` (31 with `agent_cmd`) |
| `LockAcl` | `icacls` inheritance strip + owner-only `(F)` grant | `OWNER-ONLY (F)` confirmation |
| `ExposeTls` | `tailscale up --authkey=...` (optional) + `tailscale serve --bg` | `https://<node>.<tailnet>.ts.net` |
| `RegisterDaemon` | Stop old `AnticoDaemon`/process, register Task Scheduler XML (`LeastPrivilege` or `HighestAvailable`), start | Task PID, run level |
| `HealthProbe` | HTTP GET `/healthz` (timeout 5 s) + optional `powercfg /change standby-timeout-ac 0` | Real RTT (`14 ms` local / `214 ms` cross-region), AC sleep lock |

> **Security invariant (all 4 concepts):** Never display the raw 64-hex token automatically. Default to masked (`9f4c••••a81e`). Clicking/pressing `COPY TOKEN` writes to clipboard and triggers a 1.8 s visual confirmation; holding `R` (or clicking the eye/peep icon) reveals inline until key-up / blur. Never log tokens or Tailscale auth keys.

### 0.2 Minimal Zero-Dep Animation Primitives (`src/anim.rs`)

No external animation crate required (~110 LoC):

```rust
pub const MAX_DT: f32 = 0.05; // Prevent teleporting after window drag/hibernate

#[derive(Clone, Copy)]
pub struct Spring {
    pub x: f32,
    pub v: f32,
    pub target: f32,
    pub k: f32, // stiffness
    pub c: f32, // damping (critical = 2 * sqrt(k))
}

impl Spring {
    pub fn step(&mut self, dt: f32, reduced_motion: bool) -> bool {
        if reduced_motion {
            let changed = (self.x - self.target).abs() > f32::EPSILON;
            self.x = self.target;
            self.v = 0.0;
            return changed;
        }
        let dt = dt.min(MAX_DT);
        // Semi-implicit Euler sub-stepped 2x for stiff springs
        for _ in 0..2 {
            let h = dt * 0.5;
            let a = -self.k * (self.x - self.target) - self.c * self.v;
            self.v += a * h;
            self.x += self.v * h;
        }
        let settled = (self.x - self.target).abs() < 0.001 && self.v.abs() < 0.005;
        if settled {
            self.x = self.target;
            self.v = 0.0;
        }
        !settled
    }
}

/// Fast cubic-bezier evaluator (16-iter Newton + bisection fallback)
pub fn ease_out_expo(t: f32) -> f32 {
    if t >= 1.0 { 1.0 } else { 1.0 - 2.0_f32.powf(-10.0 * t.clamp(0.0, 1.0)) }
}
pub fn ease_in_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 { 4.0 * t * t * t } else { 1.0 - (-2.0 * t + 2.0).powi(3) / 2.0 }
}
pub fn ease_out_back(t: f32, s: f32) -> f32 {
    let t = t.clamp(0.0, 1.0) - 1.0;
    1.0 + (s + 1.0) * t * t * t + s * t * t
}
```

- **Idle sleep:** Only request continuous repaint (`ctx.request_repaint()` in `egui`, subscription tick in `iced`) while at least one `Spring` or active timeline is unsettled. Zero CPU/GPU spin when idle!
- **Reduced Motion Detection:**
  - Windows: `SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, &mut enabled, 0)` (treat `enabled == 0` as `reduced_motion = true`).
  - macOS: `NSWorkspace.sharedWorkspace.accessibilityDisplayShouldReduceMotion`.
  - Manual override: global shortcut `Ctrl+Shift+M` (macOS `Cmd+Shift+M`) or footer toggle `[MOTION: ON/OFF]`.

### 0.3 Procedural Zero-Asset Synth Engine (`src/audio.rs`, optional Cargo feature `audio`)

- Synthesized entirely in Rust into `f32` PCM buffers (44.1 kHz, mono, soft-clipped `tanh(x * 1.1)`), zero WAV/OGG files bundled.
- Uses `rodio` (or tiny `cpal` callback ring buffer) behind `#[cfg(feature = "audio")]`. When compiled without `audio`, all `play(cue)` calls compile to zero-cost no-ops.
- **Default state:** `sound_enabled = false` until user explicitly flips `[AUDIO: ON]` (respects office/shared-space etiquette) — **Exception:** if user turns it on, every subsequent cue respects a `-12 dBFS` peak ceiling (`gain <= 0.25`).
- **Primitive building blocks:**
  - `sine_sweep(f0, f1, dur_ms, env_exp)`
  - `triangle(freq, dur_ms, env_exp)`
  - `white_noise_bp(center_hz, q, dur_ms, env_exp)` (1-pole/biquad state-variable bandpass)
  - `square_step(freqs: &[f32], step_ms)` (for retro handheld bleeps)

### 0.4 Universal Keyboard & Focus Rules

- `Tab` / `Shift+Tab`: cycle focus with crisp **non-blurred 2px hardware focus bracket** matching each concept's accent color.
- `Ctrl+Shift+M` (`Cmd+Shift+M`): toggle `reduced_motion`.
- `Ctrl+Shift+S` (`Cmd+Shift+S`): toggle procedural sound cues.
- `Ctrl+1..4` (`Cmd+1..4` on Complete screen): quick copy actions (`TOKEN`, `MCP JSON`, `FLEET`, `OPEN /UI`).
- `Esc`: cancel active drag (cartridge / cable / tear), close inline reveal, or dismiss error sheet.
- `Enter`: activate focused primary control (never auto-fires destructive/install action while focus is inside a text input unless `Ctrl+Enter`).
- Every drag-only affordance has a **single-key / click equivalent** (listed per concept below).

### 0.5 Performance Budget (60 FPS Even Over RDP / Software Rasterizer)

- Frame budget: **≤ 4 ms CPU** per frame (no per-frame path tessellation allocations; cache static background plates/grain textures into an offscreen bitmap/texture once on resize).
- No full-screen Gaussian blur shaders (expensive on Windows VMs / software DX12). All depth comes from crisp stepped bevels, directional ink shadows (`+2,+2` to `+6,+6` flat offset), scanline alpha rects, and stippled halftone bitmaps.

---

## 1. Concept A — `CARTRIDGE` (1989 Handheld ROM Loader)

**World & Palette:** Putty-ivory ABS chassis (`#E9E4D3`), molded recess (`#D8D1BC`), carbon legends (`#1A1B18`), CRT olive-black (`#111711`), acid phosphor (`#A6F22E`), molded red trigger (`#E03A2E` / rim `#8C1F17`).  
**Voice:** Terse 1989 Japanese hardware manual (`INSERT CART`, `LOCK OK`, `WRITE SECTOR 04/07`, `EJECT KEYCARD`).

### 1.1 Signature Interactive Mechanics

#### A1. Drag / Click-to-Seat ROM Cartridge Physics
- **Resting state:** Cartridge (`cartridge_label.svg`) sits protruding `44 px` out of the left chassis slot (`seat_t = 0.32`), angled `0°` with a subtle `2 px` vertical hover nudge on pointer-over (`Spring { k: 320, c: 26 }`).
- **Drag behavior:**
  - Pointer down inside cartridge bounds grabs Y-offset along the vertical rail track (horizontal clamped to `±1.5 px` mechanical play).
  - **Magnetic rail resistance:** From `seat_t = 0.32 → 0.72`, feels linear (`1:1` drag). From `0.72 → 0.88`, progressive mechanical detent resistance (cursor moves `1.0 px`, cart moves `0.55 px`).
  - **Snap threshold (`seat_t >= 0.78`) OR single click:** Release snaps target to `1.0` with heavy spring thunk: `Spring { k: 680, c: 28 }` (~8% bounce overshoot clamped cleanly against slot stop at `1.02` → `1.00`, creating a crisp plastic *clack*).
  - **Micro chassis recoil:** When `seat_t` hits `1.00`, the entire handheld chassis translates `+3 px` downward for `1 frame`, springs back over `90 ms` (`k: 900, c: 42`).
  - **LED power-on sequence:** At `t = 40 ms` post-seat, green power LED jumps from `#2B3B28` → `#56F04F` with a `60 ms` capacitor warm-up flicker (`1.0 → 0.35 → 1.0`). At `t = 120 ms`, CRT phosphor wakes via horizontal beam collapse-in (see A4).
  - **Release below threshold (`< 0.78`):** Springs smoothly back to `0.32` eject detent (`k: 260, c: 22`).
  - **Keyboard parity:** `Space` / `Enter` on cartridge toggles seated/ejected.

#### A2. Physical DIP-Switch Bank (4 Real Config Flags)
Mounted directly on the putty faceplate beneath the CRT bay:
- `[1] SLEEP-LOCK` → `-DisableSleep` (default `ON`)
- `[2] ARBITRARY` → `-AllowArbitraryPaths` (default `OFF`)
- `[3] ADMIN` → `-Elevated` (default `OFF`)
- `[4] TAGGED` → `-AllowTaggedPeers` (default `OFF`)
- **Interaction:** Clicking a switch OR pressing keys `1`–`4` flips the physical cream slider nub inside its recessed slot (`Spring { k: 750, c: 34 }`, `~65 ms` travel).
- **Tactile detail:** Flipping switches `[2]` (`ARBITRARY`) or `[3]` (`ADMIN`) ON briefly flashes a tiny 1-line CRT warning ticker (`! CAUTION: ELEVATED / UNSCOPED ACCESS`) and flips the switch recess indicator pip from amber to `#E03A2E`.
- **Slide-across support:** Holding left mouse button and sweeping across multiple switches flips them in series like a real DIP block.
- **Lockout during flash:** While `InstallStage` is running, a small printed plastic lock bar indicator reads `LOCKED`; clicking switches plays a dull muted thud and shakes the clicked nub `±1.5 px` over `80 ms`.

#### A3. Chunky Red `FLASH` Trigger Button
- **Prerequisite:** Disabled (dull brick `#9C4A42`, slightly recessed `-1 px`, CRT prompt reads `> INSERT CART TO ARM`) until cartridge `seat_t == 1.0` AND `NodeId` is non-empty.
- **Press physics (physical dome button):**
  - `pointer_down`: button cap drops `+4 px` on Y, bottom rim bevel collapses from `5 px` → `1 px`, inner highlight darkens 12%. Instant (`0 ms` lag on press).
  - **Hold-to-commit option OR quick click:** Quick click works immediately for fast UX; while pressed, a tiny tactile rim tick pulses.
  - `pointer_up`: rebounds over `85 ms` (`Spring { k: 620, c: 30 }`) and triggers `InstallStage::PreFlight`.

#### A4. CRT Scanline Boot Wipe & Matrix Progress
- **Power-on wipe (triggered on cartridge seat):**
  1. `0–80 ms`: Thin `2 px` bright `#A6F22E` horizontal beam expands vertically across `100%` of CRT height (`ease_out_expo`).
  2. `80–260 ms`: Text rows type in top-to-bottom (`12 ms` per row, alternating crisp phosphor alpha `0.85 → 1.0`).
  3. Subtle static scanline overlay: horizontal `1 px` bars at `10%` black opacity baked once into a reusable texture.
- **Install progress matrix (during `PreFlight..HealthProbe`):**
  - 7 × 16-block phosphor matrix meter; each stage fills its block group with discrete stepped quantization (no smooth SaaS progress bar!). Each completed block briefly flashes `100%` white-green `#E8FFBF` for `90 ms` before settling to `#A6F22E`.
- **Stage complete wipe:** Single rapid vertical CRT degauss-free sweep line (`180 ms`) reveals `100% VERIFIED · SHA256 OK`.

#### A5. Barcode Ejection Card (Complete State)
- On `Complete`, cartridge mechanically slides out to `seat_t = 0.0` (`Spring { k: 220, c: 19 }`, slight satisfying pop-bounce at top stop), simultaneously ejecting a crisp **serialized foil node keycard** upward/right out of the secondary print slot (`y: +80 px → 0 px`, `ease_out_back(t, 1.3)`, `380 ms`).
- Card displays: `spain-1`, `https://spain-1.ts.net/ui`, masked 64-hex token, deterministic 256-bit barcode matrix bars derived from SHA-256 of the token (never the raw token itself — safe to screenshot!).
- Clicking `COPY TOKEN` triggers a thermal-receipt line sweep across the barcode (`160 ms`) and swaps caption to `COPIED [OK]` for `1.8 s`.
- **Re-insert / Reset:** Pressing `E` or clicking `EJECT / NEW` slides the keycard back into the slot and resets to `Idle` for provisioning a second node.

### 1.2 Error & Edge-Case UX
- **Missing Tailscale / Port busy / UAC denied:** CRT blinks red-tinted inverse block banner (`ERR 0x03: PORT 8765 BUSY`) + `RETRY [ENTER]` and `DIAG [D]` keys. Cartridge stays seated; no progress lost.
- **Existing config detected:** CRT prompts `CFG FOUND: KEEP TOKEN? [Y/N]` with physical arrow-key selection.

### 1.3 Keyboard Shortcuts (`CARTRIDGE`)
| Key | Action |
|---|---|
| `Space` (cart focused) / `I` | Insert or eject ROM cartridge |
| `1` / `2` / `3` / `4` | Toggle DIP switches 1–4 (`SLEEP-LOCK`, `ARBITRARY`, `ADMIN`, `TAGGED`) |
| `N` | Focus `NODE ID` input field |
| `F` / `Ctrl+Enter` | Depress `FLASH` trigger (if armed) |
| `E` | Re-eject keycard / start another node |
| `Ctrl+1/2/3` | Copy Token / Copy MCP JSON / Open `/ui` |
| `R` (hold) | Momentarily reveal masked token on keycard |

### 1.4 Synth & Hardware Sound Cues (`CARTRIDGE`)
| Event | Procedural Waveform | Duration | Peak Gain |
|---|---|---|---|
| Cart hover detent | `white_noise_bp(2400 Hz, Q=4.0)` | `14 ms` | `-24 dBFS` |
| Cart seat *thunk* | `sine_sweep(190→62 Hz)` + `white_noise_bp(900 Hz, Q=2.5)` @ +4 ms | `75 ms` | `-12 dBFS` |
| Power LED blip | `square_step(&[880.0, 1320.0], 28)` | `56 ms` | `-18 dBFS` |
| DIP switch click | `white_noise_bp(3600 Hz, Q=6.0)` + `sine(310 Hz)` | `18 ms` | `-18 dBFS` |
| `FLASH` button press | `triangle(140→75 Hz)` + noise tick | `36 ms` | `-14 dBFS` |
| Matrix block complete | `square_step(&[523.25 + stage*70], 22)` | `26 ms` | `-20 dBFS` |
| Keycard eject zip | `white_noise_bp(1200→2600 Hz sweep)` + soft bell `square_step(&[659.25, 987.77, 1318.5], 45)` | `185 ms` | `-14 dBFS` |
| Error buzz | `square_step(&[165.0, 146.8], 70)` | `140 ms` | `-16 dBFS` |

### 1.5 `reduced_motion` Fallback
- Cartridge swaps instantaneously between ejected (`0.32`), seated (`1.00`), and keycard-out states with a crisp `1 px` state border flash (`120 ms` solid opacity, no recoil or bounce).
- CRT boot skips the beam-expand animation; shows all lines immediately at full contrast.
- Matrix blocks snap cleanly per stage without pulsing flash.
- Barcode card appears immediately in resting position.

### 1.6 Rust Implementation Notes (`egui` / `iced` / `wgpu`)
- **Best fit:** `egui::Painter` custom widgets — zero shaders needed. CRT scanlines and chassis micro-grain baked into one `512×512` `ColorImage` texture at startup.
- **Complexity:** Low–medium (~550 LoC UI + ~110 LoC `anim.rs`).
- **Trap to avoid:** Clamp cartridge drag Y strictly within slot bounds *before* computing `seat_t` so fast mouse flicks never overshoot visually outside the chassis bezel.

---

## 2. Concept B — `FLIGHT DECK` (ATC Radar & Modular Eurorack Patchbay)

**World & Palette:** Matte tarmac olive-charcoal (`#0D100E`), brushed gunmetal panels (`#171C18` / `#2D362F` hairlines + hex screw dots), tungsten amber phosphor (`#F5A623`), aviation off-white (`#E4E6DC`), muted khaki (`#8A9486`), clearance green (`#4BD17E`), guard red (`#D93829`).  
**Voice:** Terse ICAO avionics & Eurorack patch labeling (`SQUAWK 7421`, `CLEARANCE GRANTED`, `ALT: TLS/443`, `FUEL: AC-LOCK`).

### 2.1 Signature Interactive Mechanics

#### B1. Drag-to-Patch Eurorack Cable Physics
Sockets arranged in two tactile metal bays:
- **Left Source Jacks (Fixed):** `NODE` (local machine), `WORK:\` (workspace scope)
- **Right Bus Jacks (Target):** `TAILSCALE` (mesh ingress), `DAEMON` (`AnticoDaemon` task), `HTTPS` (`tailscale serve :443`)
- **Core required patches to arm:**
  1. `NODE` → `TAILSCALE`
  2. `NODE` → `DAEMON`
  3. `TAILSCALE` → `HTTPS`
  - Optional jumper: `WORK:\` → `DAEMON` (switches `SCOUT` scoped vs `COMMANDER` arbitrary; clicking a jack directly also auto-routes for zero-friction onboarding!).
- **Catenary sag cable rendering:**
  - Each patch cable renders as a **2-point sagging quadratic/cubic Bézier** with gravity droop proportional to horizontal span (`sag = 28.0 + dist * 0.22`), drawn in 3 layered strokes: dark drop shadow (`+3,+5`, `#050706` @ 45%), colored rubber jacket (`3.5 px` amber/green/teal), top specular ridge (`1.0 px`, +25% lighter).
  - Active dragged cable tip tracks cursor with damped inertia (`Spring { k: 420, c: 22 }`) so whipping the plug feels weighty!
  - **Magnetic jack capture:** Within `26 px` radius of a valid compatible target jack, the jack's inner brass ring brightens to `#F5A623` and the cable tip subtly pulls toward the hole center (`strength = 0.45`). Incompatible jack pulses muted red once and refuses snap.
  - **Plug-in detent:** On connect, jack ferrule scales `1.0 → 1.18 → 1.0` (`110 ms`, `ease_out_back`), annunciator transitions `OFF → AMBER`, and cable sag executes a **single subtle damped strum** (`Spring { k: 180, c: 12 }`, initial vertical velocity `+120 px/s`).
  - **Unplug:** Grab any plugged end and pull `> 20 px` away (or right-click / press `Backspace` when focused).
  - **One-click / Quick-Patch:** Pressing `P` or clicking `[AUTO-PATCH]` fires all required cables in crisp `110 ms` stagger intervals for users who want speed over play.

#### B2. Guarded Flip-Up Red Safety Cover (`ARM & DEPLOY`)
Classic fighter/Apollo switch guard sitting over the physical metal toggle switch:
- **Closed state (default):** Translucent red-striped safety shroud lies flat (`guard_angle = 0.0°`) over the `DEPLOY` toggle; clicking the toggle directly deflects with a subtle knock (`±2 px` shake) and shows `LIFT GUARD FIRST`.
- **Flipping the guard:**
  - Click/drag upward OR press `G`.
  - Cover pivots smoothly around top hinge (`guard_angle: 0° → 108°`, foreshortened 2.5D polygon projection scaling height by `cos(angle)` + swapping to underside highlight above `90°`, `Spring { k: 340, c: 20 }`).
  - **Armed illumination:** Once `guard_angle > 85°` AND all required cables are patched, the metal toggle tip glows crisp amber and a tiny cockpit caption reads `ARMED // READY`.
  - **Auto-close safety:** If left armed and untouched for `20 s`, guard stays open (never snatches away from user while reading) — only auto-closes on `Esc`, `G`, or after `Complete` state is acknowledged.
- **Throwing the switch:** Click toggle OR press `F` / `Ctrl+Enter`. Metal bat snaps from `DOWN` (`-35°`) → `UP` (`+35°`) in `55 ms` (`Spring { k: 950, c: 36 }`) and launches `InstallStage::PreFlight`.

#### B3. Live `/healthz` RTT-Synced ATC Radar Sweep
- **Sweep rotation period** tracks real measured latency (clamped for comfort):
  - Idle (pre-probe): steady `4.0 s / rev` (`90°/s`).
  - During `HealthProbe` / `Complete`: `period_ms = clamp(rtt_ms * 10.0, 1800.0, 5200.0)` — a `214 ms` Spain–India peer sweeps at `2.14 s / rev`, while a local `14 ms` loopback locks into a brisk confident `1.8 s / rev`.
- **Phosphor persistence wedge:** Trail of `6` stepped concentric arc slices behind the leading sweep ray (`14% → 1%` opacity in `#F5A623` while patching, shifting smoothly to `#4BD17E` once `Complete`). Zero heavy fragment shaders required — simple pre-computed triangle fan in `egui::Painter`!
- **Target blip ping:** Every time the sweep angle crosses the `SPAIN-1` reticle azimuth (`~218°`):
  1. Target blip expands from `4 px → 18 px` ring (`opacity: 0.9 → 0.0`, `650 ms`, `ease_out_expo`).
  2. Geodesic dashed arc between `MAC-HUB (IN)` and `SPAIN-1 (ES)` brightens one step.
  3. Subtle live telemetry readout ticks real RTT (`214 MS`, updates on real background `/healthz` poll every `5 s` while open).

#### B4. Annunciator Lamp Strip & `LAMP TEST`
Six crisp bevelled square annunciators across the upper bezel:
`[PWR]` · `[MESH]` · `[ACL]` · `[TLS]` · `[SVC]` · `[SYNC]`
- **Real state mapping:**
  - `PWR`: Lit green once `PreFlight` passes (AC power / binary ready).
  - `MESH`: Amber during Tailscale probe → green when `tailscale status` OK.
  - `ACL`: Lit green after `LockAcl` (`icacls` locked owner-only).
  - `TLS`: Lit green after `ExposeTls` (`tailscale serve --bg`).
  - `SVC`: Lit green after `RegisterDaemon` (`AnticoDaemon` running).
  - `SYNC`: Lit green after `HealthProbe` returns HTTP `200 OK` (`/healthz`).
- **Incandescent warm-up:** Each lamp transitions off→on in `45 ms` (`#242925 → #FFF3C4 → target color`) to mimic filament snap rather than sterile instant LED swap.
- **Physical `TEST` button (or key `T`):** Momentarily illuminates all 6 lamps in a classic cockpit `PRESS-TO-TEST` burst (`PWR/MESH/ACL/TLS/SVC/SYNC` all hot amber/green + crisp relay tone), proving every lamp works before deployment.

### 2.2 Error & Edge-Case UX
- Failed stage flips its corresponding annunciator to **solid steady red `#D93829` + slow 1 Hz outer frame flash** (never rapid strobing, safe under WCAG 2.3.1), pauses the radar sweep wedge on that azimuth, and prints a concise ATC advisory strip (`UNABLE: PORT 8765 IN USE — RETRY [ENTER]`).
- Cable fault: if `tailscale` CLI is missing, the `TAILSCALE → HTTPS` cable visually loosens to half-opacity dashed line so the exact missing link is obvious at a glance.

### 2.3 Keyboard Shortcuts (`FLIGHT DECK`)
| Key | Action |
|---|---|
| `P` | Auto-patch all required Eurorack cables (staggered) |
| `Tab` + `Space` | Pick up / drop / connect focused patch jack |
| `W` | Toggle optional `WORK:\` scope jumper |
| `T` | Momentary annunciator `LAMP TEST` |
| `G` | Flip red safety guard cover `OPEN / CLOSED` |
| `F` / `Ctrl+Enter` | Throw `ARM & DEPLOY` toggle switch (requires guard open + patched) |
| `N` | Focus `CALLSIGN / NODE ID` input |
| `Ctrl+1/2/3/4` | Copy Token / Copy MCP JSON / Copy Fleet / Open `/ui` |

### 2.4 Synth & Hardware Sound Cues (`FLIGHT DECK`)
| Event | Procedural Waveform | Duration | Peak Gain |
|---|---|---|---|
| Patch jack plug-in | `sine_sweep(420→180 Hz)` + crisp metal click `white_noise_bp(4200 Hz, Q=7)` | `42 ms` | `-14 dBFS` |
| Patch jack unplug | `sine_sweep(210→360 Hz)` | `28 ms` | `-18 dBFS` |
| Safety guard flip | Plastic hinge creak `white_noise_bp(1600→900 Hz)` + latch snap | `68 ms` | `-15 dBFS` |
| Toggle switch clack | Dual transient `white_noise_bp(2800 Hz, Q=5)` + `sine(155 Hz)` | `24 ms` | `-12 dBFS` |
| Radar ping (subtle, optional!) | Pure `sine(1174.66 Hz)` (D6) exponential tail | `280 ms` | `-24 dBFS` (ultra-soft!) |
| Lamp test relay | Low `triangle(120 Hz)` hum + click | `90 ms` | `-19 dBFS` |
| Clearance granted | Crisp dual aviation chime `sine(880 Hz) → sine(1318.5 Hz)` | `220 ms` | `-15 dBFS` |
| Master caution error | Soft twin muted tone `triangle(440 Hz)` ×2 (`160 ms` gap) | `340 ms` | `-16 dBFS` |

> **Audio restraint:** Radar ping defaults to *silent* separately from UI clicks (separate micro-toggle `PING`) so users who leave `/setup` open don't get pinged forever.

### 2.5 `reduced_motion` Fallback
- Radar sweep angle freezes at fixed `218°` facing `SPAIN-1` reticle with static highlight wedge; blip ring displays as a crisp static double-bracket lock icon.
- Patch cables connect instantly without strum/inertia; safety guard snaps cleanly between `CLOSED` and `OPEN` visual glyphs.
- Annunciator lamps toggle cleanly with zero filament flicker or flash.

### 2.6 Rust Implementation Notes (`egui` / `iced` / `wgpu`)
- **Best fit:** `egui::Painter` or `iced::widget::Canvas` — cubic Bézier cables (`egui::Shape::CubicBezier`), hex screw dots, and triangle-fan radar trail run effortlessly at `< 1.8 ms` CPU/frame.
- **Complexity:** Medium (~720 LoC UI + ~110 LoC `anim.rs`).
- **Trap to avoid:** Compute jack hit-tests against a generous `26 px` radius (bigger than the `11 px` drawn socket) so dragging cables with a trackpad feels forgiving and magnetic, never fiddly.

---

## 3. Concept C — `PRESS` (Swiss Risograph Boarding Pass & Stamp Machine)

**World & Palette:** Sun-bleached newsprint (`#F6F1E7`), two-ink risograph cobalt (`#1638A6`) + fluorescent coral-tomato (`#E8432E`), raw carbon (`#111111`). Zero dark-mode cliches, zero gradients — pure registration, ink, paper fiber, and crisp `1 px` rules.  
**Voice:** Swiss museum / Japanese rail transit lithography (`DRAFTING THE PASS`, `FROM: MAC-HUB → TO: SPAIN-1`, `BERTH: 127.0.0.1:8765`, `COMMISSIONED`).

### 3.1 Signature Interactive Mechanics

#### C1. Live Typographic Slip Drafting
Every keystroke in `NODE ID`, `TAILSCALE USER`, or `WORKSPACE` physically updates the boarding-pass slip in real time with **analog typesetting feel**:
- **Changed-field ink flash:** Updated value renders momentarily at `0.65` cobalt opacity with a tiny `1 px` registration slip (`dx: +1.5 px → 0 px`, `140 ms`, `ease_out_expo`), settling crisply onto the baseline as wet ink dries.
- **Oversized numeral bleed:** Background ticket issue numeral (`01`, `02`…) subtly shifts horizontally `±2 px` as the user moves focus between ticket sections (`parallax_factor = 0.04`, `Spring { k: 210, c: 24 }`).
- **Live hairline rule drawing:** On initial mount, horizontal `1 px` carbon divider rules draw left-to-right in `40 ms` staggered succession (`260 ms` total, `ease_out_cubic`), making the ticket feel fresh off the drum press.
- **Deterministic ticket serial:** Auto-computes a clean transit barcode + check-digit (`ES-8765-A`) right inside the slip margin.

#### C2. Perforated Tear-Off Voucher Animation (Scissors / Rip to Reveal Token)
Separating the main boarding pass from the right-hand (or bottom) token voucher is a dashed scissor perforation (`✂`) with semicircular punch notches top & bottom.
- **Pre-install:** Tear stub holds the bold `PROVISION` ticket-punch button. Clicking it (or pressing `F`) punches a crisp semicircular hole notch (`hole_r: 0 → 7 px`, `90 ms`) right beside `PROVISION`, advances the 6-item printed receipt checklist (`01 SHA-256` … `06 HEALTH 14ms`) row by row like a thermal printer.
- **Post-install (The Wow Moment — Reveal Token Stub):**
  - The voucher stub becomes interactive along the dashed perforation!
  - **Drag-to-rip:** Dragging the stub downward (or clicking the `✂` scissors handle icon / pressing `T`) drives a normalized `tear_t` (`0.0 → 1.0`).
  - As `tear_t` advances:
    - A jagged paper-fiber edge splits progressively top-to-bottom along the perforation.
    - The detached stub pivots outward slightly from its bottom corner (`rot: 0° → +11°`, `dx: +0 → +26 px`, `dy: +0 → +18 px`), revealing the masked bearer token band (`9f4c••••a81e`) printed in cobalt ink beneath the perforated mask!
    - Completing `tear_t >= 0.65` finishes the rip cleanly with spring snap (`Spring { k: 300, c: 18 }`), dropping `3–4` tiny `3×3 px` paper confetti specks downward (`gravity = 520 px/s²`, fade out over `420 ms`).
    - Re-stitch/reprint (`E` or `ISSUE NEXT PASS`) slides a crisp new pass in from the left (`dx: -40 px → 0 px`).

#### C3. Physical Rubber-Stamp Slam (`COMMISSIONED`)
The single most unforgettable moment of Concept C — fired the instant `HealthProbe` returns `200 OK`:
1. **Anticipation (`0–90 ms`):** Rotated coral-tomato stamp graphic (`riso_stamp.svg`, `-11°`) lifts slightly in from off-canvas upper-right (`scale: 2.3 → 1.85`, `opacity: 0.0 → 0.35`, subtle shadow separation grows).
2. **Slam (`90–155 ms`):** Drops brutally onto the ticket corner (`scale: 1.85 → 0.96`, `ease_in` cubic, zero soft float!).
3. **Impact Micro-Shake (`155–275 ms`):**
   - Entire boarding pass canvas executes a damped vertical/diagonal thump (`dy: +6 → -3 → +1.5 → 0 px`, `rot: +0.5° → -0.25° → 0°`, `120 ms`).
   - **Registration offset bleed:** Stamp's secondary cobalt ghost layer lands slightly offset (`dx: +2.5 px, dy: -2.0 px`) at `18%` multiply-style opacity — authentic twin-drum risograph misregistration!
4. **Ink Dry/Settle (`155–420 ms`):** Stamp settles `scale: 0.96 → 1.00`, opacity `0.94 → 0.88`, while crisp ink-texture speckles mask cleanly inside the stamp border (pre-baked 1-bit stipple mask alpha).
5. **Re-stamp delight:** Clicking the stamped corner after completion replays a satisfying dry-reprint bounce (`scale: 1.0 → 0.94 → 1.0` + subtle thud).

### 3.2 Error & Edge-Case UX
- On failure, instead of `COMMISSIONED`, a horizontal coral-red correction stamp slams cleanly across the status band: **`VOID // RETRY`** with exact monospace failure line below (`EX: PORT 8765 BUSY`). No panic dialogs — crisp paper receipt honesty.
- Existing config found: prints a tidy cobalt marginalia note `EXISTING PASS ON FILE — TOKEN RETAINED`.

### 3.3 Keyboard Shortcuts (`PRESS`)
| Key | Action |
|---|---|
| `Tab` | Jump cleanly between manifest ticket fields (`NODE`, `PASSENGER`, `CARGO`, `BERTH`, `POWER`) |
| `F` / `Ctrl+Enter` | Punch `PROVISION` ticket stub |
| `T` / `Space` (on stub) | Run perforated scissors/rip animation to reveal token stub |
| `S` (post-complete) | Replay rubber-stamp slam animation |
| `R` (hold) | Reveal raw token inside torn voucher slot |
| `Ctrl+1/2/3/4` | Copy Token / Copy MCP / Copy Fleet / Open `/ui` |
| `E` | Issue next blank boarding pass |

### 3.4 Synth & Hardware Sound Cues (`PRESS`)
| Event | Procedural Waveform | Duration | Peak Gain |
|---|---|---|---|
| Typewriter / key entry | Short damped `white_noise_bp(3100 Hz, Q=3.5)` | `16 ms` | `-24 dBFS` |
| Checklist row print | Rapid soft dot-matrix chirp `square_step(&[1800.0, 2200.0], 8)` | `18 ms` | `-23 dBFS` |
| Ticket punch | Crisp mechanical hole-clip `white_noise_bp(1800 Hz, Q=2.5)` + `sine(260→110 Hz)` | `45 ms` | `-14 dBFS` |
| Perforation rip | Band-swept tearing paper noise `white_noise_bp(2200→4800 Hz)` modulated with 18 Hz AM flutter | `260 ms` | `-16 dBFS` |
| **Rubber-stamp slam** | Heavy woody desk thud `sine_sweep(135→48 Hz)` + damped paper slap `white_noise_bp(620 Hz, Q=1.4)` | `125 ms` | `-11 dBFS` |
| Copy confirmation | Soft bell ding `sine(1568 Hz)` (G6) | `140 ms` | `-20 dBFS` |
| `VOID` error stamp | Deeper muted thud `sine_sweep(98→42 Hz)` | `140 ms` | `-13 dBFS` |

### 3.5 `reduced_motion` Fallback
- Rules and text render instantly without draw-on sweeps or parallax drift.
- Perforated stub switches cleanly between `ATTACHED` and `TORN [TOKEN MASK REVEALED]` on click/`T` with zero confetti or flying paper.
- `COMMISSIONED` stamp appears immediately in its final rotated `-11°` misregistered position with a crisp solid `1 px` coral highlight border fade (`150 ms`). Zero screen shake.

### 3.6 Rust Implementation Notes (`egui` / `iced` / `wgpu`)
- **Best fit:** `egui::Painter` OR `iced` — `PRESS` is **actually the easiest and lightest of all 4 to make look jaw-dropping in pure Rust!** Flat paper texture (`256×256` warm noise tile), sharp rotated vector stamp (`tiny-skia`/pre-tessellated path or embedded alpha mask), crisp typography — runs under **`1.1 ms` CPU/frame** everywhere.
- **Complexity:** Low (~480 LoC UI + ~110 LoC `anim.rs`).
- **Trap to avoid:** `egui` text cannot easily rotate arbitrarily without custom mesh vertex transforms (`Shape::Callback` or pre-rotated glyph texture); **render `COMMISSIONED` stamp SVG/text as a baked RGBA sprite texture once at startup** for buttery rotated slam scaling (`0.05 ms` draw cost!).

---

## 4. Concept D — `FORGE` (Isometric Mecha Server-Tower Builder)

**World & Palette:** Volcanic basalt (`#181412`), machined dark clay (`#221D19` / `#382F2A` bevel hairlines), molten gold (`#F2B84B`), forge teal (`#34BFA3`), warm chalk (`#F2ECE1`).  
**Voice:** Crisp *Into the Breach* / *Citizen Sleeper* tactical RPG UI (`LOADOUT & CLASS`, `DEPLOY UNIT`, `SECTOR CLEARED`, `UNIT SPAIN-1 DEPLOYED`, `30 TOOLS ARMED`).

### 4.1 Signature Interactive Mechanics

#### D1. Live Class Select & Recomputing Stat Bars
Three clickable tactical unit cards on the right bay (`1` / `2` / `3` keys or click):

| Class | Real `antico` Flags Set | `CONTAINMENT` | `TOOLKIT` | `AC ARMOR` | `MESH SPEED` |
|---|---|---|---|---|---|
| **`SCOUT`** *(default)* | Workspace-scoped (`C:\work`), `LeastPrivilege`, AC sleep-lock ON | **`96`** | **`30/30`** | **`100`** | **`214 ms`** *(or live probe)* |
| **`COMMANDER`** | `-AllowArbitraryPaths`, `-Elevated` (Admin), AC sleep-lock ON | **`42`** *(drops gold → coral warning!)* | **`30/30`** | **`100`** | **`214 ms`** |
| **`GHOST`** | `-AllowTaggedPeers` (`tag:spain-node`), scoped `C:\work`, AC sleep-lock ON | **`98`** | **`30/30`** | **`100`** | **`214 ms`** |

- **Card selection physics:**
  - Active card lifts `-3 px` on Y (`Spring { k: 500, c: 32 }`), outer border snaps crisp `#F2B84B` (`1.5 px`), subtle inner corner bracket ticks expand `4 px → 8 px`.
  - Unselected cards dim opacity subtly (`0.72`), never muddy blur.
- **Stat bar delta animation:**
  - Each bar animates smoothly to its new width over `240 ms` (`ease_out_expo`).
  - **Ghost delta preview (signature *Into the Breach* feel!):** Hovering an unselected class card previews the stat delta **without committing**: gains flash crisp teal `#34BFA3` extending past the current bar, losses pulse muted coral `#E05A47` sliced off the trailing edge!
  - Numeric labels interpolate with crisp integer tick stepping (no jittery decimals).
- **Live chassis preview:** Switching class updates subtle blueprint callout tags on the left isometric viewport (`SCOPE: C:\work` vs `SCOPE: FULL FS` vs `AUTH: TAGGED ACL`).

#### D2. Snap-In 5-Layer Isometric Tower Assembly Animation
Left viewport displays the isometric mecha server-tower (`isometric_core.svg` split into 5 vertical modular layers mapped directly to the real install pipeline):
1. **`[1] CHASSIS`** ← `PreFlight` + `VerifyBinary` (SHA-256)
2. **`[2] KEY CORE`** ← `InitConfig` (64-hex token generation)
3. **`[3] ACL SHIELD`** ← `LockAcl` (`icacls` owner-only lock)
4. **`[4] WG ANTENNA`** ← `ExposeTls` (`tailscale serve --bg`)
5. **`[5] IGNITION`** ← `RegisterDaemon` + `HealthProbe` (`/healthz` + `powercfg`)

- **Assembly choreography (per completed stage):**
  1. Incoming module spawns `46 px` above its seated isometric slot (`opacity: 0.0 → 1.0`).
  2. Drops into position with decisive mechanical snap (`Spring { k: 620, c: 28 }`, crisp `12%` downward settle bounce).
  3. On contact: **3 px isometric lock seam ring** expands outward in `#F2B84B` (`180 ms`, fade to 0) + crisp micro viewport kick (`dy: +2.5 px → 0 px`, `75 ms`) + slot chip transitions `[DIM] → [TEAL ONLINE]`.
  4. **Build beam guides:** Four thin `1 px` dashed blueprint alignment rails briefly flash (`140 ms`) along the vertical corners of the incoming module while descending.
- **Hover-to-inspect:** Hovering any assembled layer chip highlights that layer in the tower and shows exact artifact metadata (`%USERPROFILE%\.antico\token`, `OWNER:(F)`).

#### D3. Ignition Charge Bar → `NODE ONLINE · SECTOR SPAIN-1`
- Triggered when clicking **`DEPLOY UNIT`** (gold `#F2B84B` trigger):
  - Button depresses cleanly (`+3 px` Y, rim collapses), transforming into an active horizontal segmented **IGNITION CHARGE BAR** across the bottom of the bay.
  - Bar advances in crisp discrete cell chunks (`20` cells) synced to stages `1..5` (`1–4` fill molten gold `#F2B84B`, final `HealthProbe` cell completion sweeps the entire bar from gold → forge teal **`#34BFA3`** left-to-right over `260 ms`!).
- **Victory banner (`SECTOR CLEARED`):**
  - Tower hits `[5/5] ONLINE` — subtle vertical power conduit line illuminates bottom-to-top inside the isometric core (`220 ms`).
  - Crisp `Geist Pixel` header locks in: **`UNIT SPAIN-1 DEPLOYED`** + subtitle **`NODE ONLINE · SECTOR SPAIN-1`**.
  - **Telemetry strip:** `200 OK · 14ms · 30 TOOLS ARMED` (real `/healthz` latency).
- **Loot / Key Drops inventory row:**
  - Four tactile RPG item slots drop into row with `65 ms` stagger (`dy: +16 px → 0 px`, `ease_out_back(t, 1.25)`):
    - `[TOKEN.KEY]` (copy masked bearer token)
    - `[MCP.JSON]` (copy single-node MCP config)
    - `[FLEET.CFG]` (copy fleet entry JSON)
    - `[LIVE /UI]` (launch browser to `https://<node>.ts.net/ui`)
  - Hovering a loot slot raises it `-2 px` and flips border to `#34BFA3`; clicking triggers a crisp inventory-claim flash (`150 ms` teal wash) and copies immediately.

### 4.2 Error & Edge-Case UX
- Failed layer halts mid-drop **6 px above its socket**, outlines in muted coral `#E05A47`, displays tactical diagnostic tag (`SHIELD FAULT: ICACLS DENIED`), and exposes `RETRY LAYER [ENTER]` without tearing down already-assembled layers below it.

### 4.3 Keyboard Shortcuts (`FORGE`)
| Key | Action |
|---|---|
| `1` / `2` / `3` | Select unit class (`SCOUT` / `COMMANDER` / `GHOST`) |
| `N` | Focus Node ID input |
| `F` / `Ctrl+Enter` | Hit `DEPLOY UNIT` (starts tower assembly) |
| `↑` / `↓` (post-complete) | Inspect assembled tower layers `[1..5]` |
| `Ctrl+1/2/3/4` | Claim loot drop (`TOKEN.KEY`, `MCP.JSON`, `FLEET.CFG`, `LIVE /UI`) |
| `R` (hold) | Peek masked token inside `TOKEN.KEY` slot |
| `E` | Deploy next unit (`SECTOR RESET`) |

### 4.4 Synth & Hardware Sound Cues (`FORGE`)
| Event | Procedural Waveform | Duration | Peak Gain |
|---|---|---|---|
| Class select hover | Soft tactical pip `sine(660 Hz)` | `18 ms` | `-24 dBFS` |
| Class select lock | Dual crisp synth click `triangle(330 Hz) → triangle(495 Hz)` | `48 ms` | `-16 dBFS` |
| Tower layer snap-in | Heavy hydraulic lock `sine_sweep(170→58 Hz)` + crisp metallic latch `white_noise_bp(2400 Hz, Q=5)` (pitch rises `+1` semitone per layer `1..5`!) | `95 ms` | `-13 dBFS` |
| Ignition bar charge tick | Short harmonic pulse `sine(220 + pct * 330 Hz)` | `28 ms` | `-22 dBFS` |
| **`NODE ONLINE` chord** | Warm indie-game fifth arpeggio `triangle(261.6, 392.0, 523.25, 659.25 Hz)` (`55 ms` stagger) | `380 ms` | `-14 dBFS` |
| Loot slot copy/claim | Crisp coin/key chime `sine(1046.5 → 1318.5 Hz)` | `85 ms` | `-18 dBFS` |
| Layer fault alert | Low muted brass-like buzz `triangle(146.8 Hz → 110 Hz)` | `180 ms` | `-15 dBFS` |

### 4.5 `reduced_motion` Fallback
- Class card selection swaps borders & stat widths immediately (still shows static teal/coral delta markers on hover!).
- Isometric tower layers appear solidly in-slot as each stage completes (instant color fill from wireframe ghost → full basalt/gold/teal layer, no drop or bounce).
- Ignition charge bar advances discretely per completed stage; loot slots appear together at once with no stagger.

### 4.6 Rust Implementation Notes (`egui` / `iced` / `wgpu`)
- **Best fit:** Split `isometric_core.svg` into **5 clean layer SVGs** (`layer_1_chassis.svg` … `layer_5_ignition.svg`) rasterized once into mipmapped/HiDPI RGBA textures via `resvg` (or pre-baked tiny PNGs via `include_bytes!` + already-present `image` crate!). Compositing 5 textured quads with Y-offset springs costs **`< 0.3 ms` CPU/frame** — zero 3D engine or heavy `wgpu` shader required!
- **Complexity:** Medium (~680 LoC UI + ~110 LoC `anim.rs`).
- **Trap to avoid:** Pre-check layer draw order strictly bottom-to-top (`1 → 2 → 3 → 4 → 5`) so falling upper modules naturally sit behind lower foreground lips where isometric overlap occurs.

---

## 5. Side-by-Side Implementation Matrix

| Dimension | `A // CARTRIDGE` | `B // FLIGHT DECK` | `C // PRESS` | `D // FORGE` |
|---|---|---|---|---|
| **Peak Wow Moment** | Cart *clack* spring + CRT beam + barcode card eject | Guarded red cover flip + live RTT radar + cable strum | Perforated tear-off rip + rubber-stamp slam w/ ink bleed | Hover delta stat preview + 5-layer tower snap + loot drops |
| **Pure-Rust Craft Cost** | Low–Med (~550 LoC) | Medium (~720 LoC) | **Lowest (~480 LoC)** | Medium (~680 LoC) |
| **Ideal Rendering Path** | `egui::Painter` + 1 grain tile | `egui::Painter` / `iced::Canvas` | `egui::Painter` + 1 stamp sprite | `egui` + 5 pre-baked layer textures |
| **Frame Cost (CPU)** | ~1.4 ms | ~1.8 ms | **~1.1 ms** | ~0.9 ms *(baked layers)* |
| **Keyboard Parity** | 100% (`I`, `1–4`, `F`, `E`) | 100% (`P`, `T`, `G`, `F`) | 100% (`F`, `T`, `S`, `E`) | 100% (`1–3`, `F`, `↑/↓`, `Ctrl+1–4`) |
| **Audio Personality** | 1989 plastic & square-wave bleeps | Relays, toggle clacks & soft ping | Paper tear, punch & woody stamp thud | Hydraulic snaps & warm synth fifths |
| **Reduced-Motion Clarity** | Excellent (instant lock + crisp CRT) | Excellent (frozen reticle + lamps) | **Flawless (feels like print!)** | Excellent (wireframe → solid swap) |
| **Risk on RDP / VM GPU** | Very Low | Low (many Bézier segments) | **Virtually Zero** | Very Low *(textured quads)* |

### Engineering Recommendation on Shared Architecture
Keep the **entire install pipeline, `Spring` physics struct, `ReducedMotion` detector, and optional `SynthCue` engine completely skin-agnostic**. That way, whichever concept the Master picks ships cleanly as a lean ~7–9 MB self-contained `antico-setup.exe` (including the embedded 6.0 MB `antico.exe` payload), and switching or theming later requires only swapping a single view module (`src/views/{cartridge,flightdeck,press,forge}.rs`).
