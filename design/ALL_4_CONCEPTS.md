# `antico-setup.exe` — All 4 Approved Installer Concepts

> **Visual showcase:** [`all_4_concepts_board.png`](./all_4_concepts_board.png) (2×2 matte `#111110` comparison board)  
> **Companion engineering specs:** [`INTERACTION_SPECS.md`](./INTERACTION_SPECS.md) (physics, springs, audio, keyboard parity, `reduced_motion`) · [`RUST_BUILD_PLAN.md`](./RUST_BUILD_PLAN.md) (toolchain audit, crate stack, payload compression, cross-compile plan)  
> **Critique status:** **`slop-hunter`: 4/4 `PASS`** · **`typographer`: 4/4 `PASS`** · **`openpencil lint`: `0` errors & `0` contrast failures across all 4 `.fig` files**

---

## 1. Side-by-Side Comparison Matrix

| | `A // CARTRIDGE` | `B // FLIGHT DECK` | `C // PRESS` | `D // FORGE` |
| :--- | :--- | :--- | :--- | :--- |
| **World** | 1989 ABS handheld ROM loader | ATC radar & modular Eurorack patchbay | Swiss risograph boarding pass & stamp machine | *Into the Breach* isometric mecha server-tower |
| **Palette** | Putty `#E9E4D3`, CRT `#111711`, acid phosphor `#A6F22E`, tactile red `#E03A2E` | Tarmac `#0D100E`, gunmetal `#171C18`, amber `#F5A623`, clearance `#4BD17E`, guard red `#D93829` | Newsprint `#F6F1E7`, cobalt `#1638A6`, coral `#E8432E` / `#BD2B19`, carbon `#111111` | Basalt `#181412`, clay `#221D19`, molten gold `#F2B84B`, forge teal `#34BFA3`, chalk `#F2ECE1` |
| **Voice** | Terse 1989 Japanese hardware manual | Terse ICAO / EICAS avionics | Swiss museum / rail transit lithography | Tactical RPG rig commissioning |
| **Typefaces** | `Silkscreen`, `Space Mono`, `Space Grotesk` | `Monaspace Krypton`, `Space Grotesk`, `Space Mono`, `IBM Plex Mono` | `Bricolage Grotesque ExtraBold`, `Space Grotesk`, `Space Mono` | `Geist Pixel`, `Space Grotesk`, `Space Mono`, `IBM Plex Mono` |
| **Vector Asset** | [`art/cartridge_label.svg`](./art/cartridge_label.svg) (`220×120`, 317 primitives) | [`art/atc_radar.svg`](./art/atc_radar.svg) (`280×280`, 154 primitives) | [`art/riso_stamp.svg`](./art/riso_stamp.svg) (`180×180`, 246 primitives) | [`art/isometric_core.svg`](./art/isometric_core.svg) (`320×300`, 277 primitives) |
| **Board Files** | [`concept_a_cartridge.png`](./concept_a_cartridge.png) · [`.fig`](./concept_a_cartridge.fig) (`1932×714`) | [`concept_b_flightdeck.png`](./concept_b_flightdeck.png) · [`.fig`](./concept_b_flightdeck.fig) (`2199×802`) | [`concept_c_press.png`](./concept_c_press.png) · [`.fig`](./concept_c_press.fig) (`2200×803`) | [`concept_d_forge.png`](./concept_d_forge.png) · [`.fig`](./concept_d_forge.fig) (`2200×803`) |
| **Signature Mechanic** | Drag/click ROM cartridge seat *thunk*, CTS DIP bank, CRT beam wipe, barcode keycard eject | Drag 3.5mm TRS Bézier patch cables, guarded red cover flip, RTT-synced radar sweep, `LAMP TEST` | Live riso typesetting, perforated tear-off voucher rip, physical rubber-stamp slam w/ ink bleed | Live class-select ghost stat deltas, 5-layer isometric tower snap-in, ignition bar → loot drops |
| **Rust Size (`eframe`/`glow` + `miniz_oxide`)** | **~7.0–7.6 MiB** | **~7.2–7.9 MiB** | **~7.1–7.8 MiB** | **~7.3–8.2 MiB** |
| **Rust Size (`winit` + `tiny-skia`)** | ~4.3–4.9 MiB | ~4.5–5.1 MiB | **~4.4–5.0 MiB** | ~4.6–5.5 MiB |
| **Build Effort & Fidelity** | ~2.5 d · **9.5/10** | ~3.5 d · **9.2/10** | **~2.0 d · 9.8/10** | ~4.0–5.0 d · **9.0/10** |
| **CPU Cost / Frame** | ~1.4 ms | ~1.8 ms | **~1.1 ms** | ~0.9 ms *(baked layers)* |
| **RDP / VM GPU Risk** | Very Low | Low | **Virtually Zero** | Very Low *(textured quads)* |

---

## 2. Concept Breakdowns

### A — `CARTRIDGE` (1989 Handheld ROM Loader)
- **Visual signature:** Molded putty-ivory ABS chassis (`#E9E4D3`) with recessed ROM slot throat, diagonal speaker grille, red CTS 4-position DIP switch bank (`SLEEP-LOCK`, `ARBITRARY`, `ADMIN`, `TAGGED`), chunky dome `FLASH` button, olive-black CRT with `#A6F22E` acid-phosphor dot-matrix display, and serialized foil `NODE KEYCARD` with deterministic barcode + tiny `VERIFIED` stamp.
- **Key interactive mechanics ([`INTERACTION_SPECS.md §1`](./INTERACTION_SPECS.md#1-concept-a--cartridge-1989-handheld-rom-loader)):**
  - Drag-or-click ROM cartridge seating with magnetic rail resistance (`0.72 → 0.88`), snap threshold `>= 0.78`, `Spring { k: 680, c: 28 }` *clack*, and 1-frame `+3 px` chassis recoil.
  - Physical DIP switches sweeping real `antico` install flags (`-DisableSleep`, `-AllowArbitraryPaths`, `-Elevated`, `-AllowTaggedPeers`), locked during write.
  - Horizontal CRT beam-expand boot wipe, 7×16 quantized phosphor matrix progress meter, and automatic cartridge ejection paired with keycard slide-out on `Complete`.
  - Audio identity (`--features audio`): muted-by-default plastic *thunk*, DIP snaps, square-wave LED blip, thermal zip eject.
- **Pure-Rust feasibility ([`RUST_BUILD_PLAN.md`](./RUST_BUILD_PLAN.md)):** `~1,300–1,650 LoC`, **~2.5 days**, **9.5/10 fidelity**. Zero shaders required — `egui::Painter` beveled panels + one baked `512×512` grain/scanline texture.
- **Review notes:** `slop-hunter PASS` (dead-on 1989 field console, crisp slot-throat depth). `typographer PASS` (`Silkscreen`/`Space Mono`/`Space Grotesk`, `ES-01 // WIN64` unclipped).

### B — `FLIGHT DECK` (ATC Radar & Modular Eurorack Patchbay)
- **Visual signature:** Matte olive-charcoal tarmac console (`#0D100E`) with hex-screwed gunmetal bays, 6 bevelled annunciator lamps (`PWR`, `MESH`, `ACL`, `TLS`, `SVC`, `SYNC`) + `LAMP TEST`, 3.5mm TRS patchbay with sagging catenary jumper cables, live amber→green `IN-ES` geodesic radar scope, guarded red flip-up safety shroud over the metal `ARM & DEPLOY` toggle, and high-contrast ICAO paper `FLIGHT PROGRESS STRIP`.
- **Key interactive mechanics ([`INTERACTION_SPECS.md §2`](./INTERACTION_SPECS.md#2-concept-b--flight-deck-atc-radar--modular-eurorack-patchbay)):**
  - Drag-to-patch cubic Bézier cables (`NODE→TAILSCALE`, `NODE→DAEMON`, `TAILSCALE→HTTPS`, optional `WORK:\` jumper) with `26 px` magnetic capture, damped strum physics, and `P` `[AUTO-PATCH]` shortcut.
  - Guarded safety shroud pivoting `0° → 108°` (`G` key) before throwing the `ARM & DEPLOY` toggle (`F`).
  - Live ATC radar sweep period locked directly to real `/healthz` RTT (`clamp(rtt_ms * 10, 1800, 5200)` ms/rev) with phosphor-wedge trail and blip ring ping; incandescent lamp warm-up + `T` `LAMP TEST`.
  - Audio identity: TRS jack snap, hinge creak, toggle clack, dual aviation chime, separately muted ultra-soft radar ping.
- **Pure-Rust feasibility:** `~1,700–2,200 LoC`, **~3.5 days**, **9.2/10 fidelity**, **9.5/10 animation**. Renders cleanly via `egui::Shape::CubicBezier` + triangle-fan radar trail (`< 1.8 ms` CPU/frame).
- **Review notes:** `slop-hunter PASS` (unmistakable cockpit + patchbay craft). `typographer PASS` (mechanical `Monaspace Krypton` glyphs). *Minor Rust-impl copy nit:* swap `ZERO-SECRET HTML` → `LOCAL BIND` on the dispatch header for 100% pure avionics copy.

### C — `PRESS` (Swiss Risograph Boarding Pass & Stamp Machine)
- **Visual signature:** Sun-bleached uncoated newsprint (`#F6F1E7`) on a `#D8D0C1` drafting mat with crop marks, strict 2-ink cobalt (`#1638A6`) + tomato coral (`#E8432E` / `#BD2B19` AA) risograph overprint, giant bled numerals (`01` / `02`), `2-INK RISO PROOF` swatch block, scissor perforation seam with punch notches, `-14°` rotated `SPAIN-1 / VERIFIED` postal stamp bleeding over `02`, serrated torn paper edges on *both* sides, and a physically detached tilted `BEARER VOUCHER · TORN` stub revealing the masked token (`9f4c••••a81e`).
- **Key interactive mechanics ([`INTERACTION_SPECS.md §3`](./INTERACTION_SPECS.md#3-concept-c--press-swiss-risograph-boarding-pass--stamp-machine)):**
  - Live analog typesetting: each keystroke flashes wet-ink cobalt registration slip (`dx: +1.5 → 0 px`), hairline rules draw left-to-right on mount, oversized numeral subtly parallaxes with focus.
  - Physical rubber-stamp slam on `200 OK` (`scale 2.3 → 0.96 → 1.00`, `120 ms` canvas thump shake, offset cobalt misregistration ghost).
  - Drag-or-press-`T` perforated tear-off rip splitting the voucher stub (`rot: 0° → +11°`, 3–4 paper specks) to reveal the bearer token + `COPY TOKEN` / `COPY MCP` / `COPY FLEET` / `OPEN /UI` buttons.
  - Audio identity: typewriter ticks, dot-matrix row print, mechanical hole punch, AM-flutter paper rip, heavy woody rubber-stamp thud.
- **Pure-Rust feasibility:** **Lowest complexity (`~1,100–1,400 LoC`, ~2.0 days)**, **highest visual fidelity (9.8/10)**, and **~1.1 ms CPU/frame**. Also the single best match for the ultra-lean `winit + tiny-skia + softbuffer` stack (`~4.4–5.0 MiB` total `.exe`, zero GPU driver requirements). Bake the rotated `COMMISSIONED` stamp as an RGBA sprite once at startup to bypass `egui` text-rotation limits.
- **Review notes:** `slop-hunter PASS` (showstopper, zero dark-UI clichés). `typographer PASS` (`Bricolage Grotesque ExtraBold` ink-trap glyphs, `PORT 8765`, `6.02 MiB` exact). *Tiny nit:* harmonize `14ms` → `14 ms` on row 06 label.

### D — `FORGE` (Isometric Mecha Server-Tower Builder)
- **Visual signature:** Volcanic basalt (`#181412`) *Into the Breach* tactical UI pairing an isometric cutaway mecha server-tower (`cold slate` standby → `molten gold + forge teal` ignited!) with 5 discrete stack slots (`[1] CHASSIS`..`[5] IGNITION`), 3 selectable class cards (`SCOUT`, `COMMANDER`, `GHOST`), 20-cell segmented stat bars (`CONTAINMENT`, `TOOLKIT`, `AC ARMOR`, `MESH SPEED`), full-width `IGNITION CHARGE` bar, 4 tactile RPG loot drop slots (`TOKEN.KEY`, `MCP.JSON`, `FLEET.CFG`, `LIVE /UI`), and crisp live combat telemetry (`200 OK · 14ms · 30 TOOLS ARMED`).
- **Key interactive mechanics ([`INTERACTION_SPECS.md §4`](./INTERACTION_SPECS.md#4-concept-d--forge-isometric-mecha-server-tower-builder)):**
  - Hovering an unselected class card renders *Into the Breach* **ghost delta previews** directly inside the stat bars (teal gains / coral losses, e.g., `COMMANDER` drops `CONTAINMENT 96 → 42`).
  - Per-stage **5-layer isometric snap-in**: each module drops `46 px` down dashed alignment rails with a `#F2B84B` lock-seam ring and `+2.5 px` viewport kick; hover any layer to inspect real artifact paths.
  - Final `HealthProbe` sweeps the 20-cell ignition bar from gold → `#34BFA3` teal, drops the 4 loot slots with `65 ms` stagger, and keeps failed layers hovering `6 px` above their socket for in-place retry.
  - Audio identity: hydraulic lock rising `+1` semitone per layer, warm fifth arpeggio `NODE ONLINE` chord, coin/key claim chime.
- **Pure-Rust feasibility:** `~2,000–2,600 LoC`, **~4.0–5.0 days**, **9.0/10 fidelity**, **9.5/10 animation**. Split `isometric_core.svg` into **5 pre-baked transparent PNG layer sprites** (avoid `resvg` runtime bloat of `+0.8–1.2 MiB`) and composite 5 textured quads (`< 0.3 ms` CPU).
- **Review notes:** `slop-hunter PASS` (ridiculous standby→ignition payoff, single-bracket HUD, pixel-sharp craft). `typographer PASS` (`Geist Pixel` headers, `PORT 8765` exact).

---

## 3. Shared Pure-Rust Foundation & Critical Catches

From [`RUST_BUILD_PLAN.md`](./RUST_BUILD_PLAN.md) & [`INTERACTION_SPECS.md`](./INTERACTION_SPECS.md):

1. **Single skin-agnostic backend (`src/installer.rs` + `src/anim.rs`):** All 4 concepts wrap the exact same 7-stage `InstallStage` pipeline mirroring `install/install_windows.ps1` (`PreFlight → VerifyBinary → InitConfig → LockAcl → ExposeTls → RegisterDaemon → HealthProbe`), with `std::thread` + raw 25-line `TcpStream` HTTP/1.1 `/healthz` probe (dropping `tokio`/`reqwest` saves **~1.5–2.5 MiB**).
2. **Verified payload compression:** Raw `antico.exe` is `6.02 MiB` (`6,307,328 B`). Compressing in `build.rs` with pure-Rust **`flate2` + `miniz_oxide`** shrinks it to **`2.43 MiB` (59.6% saved)**; **`lzma-rs`** drops it to **`1.89 MiB` (68.6% saved)**. Avoid `zstd-sys` (no Homebrew LLVM on this Mac).
3. **Mandatory `+crt-static` fix:** The current `antico.exe` dynamically imports `VCRUNTIME140.dll`. Build **both** `antico.exe` and `antico-setup.exe` with `-C target-feature=+crt-static` for true zero-dependency execution on clean Windows 10/11 machines.
4. **Bundle Latin-subsetted fonts via `include_bytes!`:** As noted by `@typographer`, OpenPencil CLI reports `saved-glyphs` (`Faithful: no`) because `.fig` files don't embed TTF binaries, and none of the target display/mono fonts exist in macOS `/Library/Fonts` or `~/Library/Fonts`. Visually every PNG rendered its genuine typeface cleanly; the real Rust build must bundle Latin-subsetted OFL `.ttf` files (`~55–140 KB` per concept) with `eframe` `default_fonts` disabled.
5. **Security & accessibility invariants across all 4:** Token masked by default (`9f4c••••a81e`, hold `R` to peek), 100% keyboard parity for every drag interaction, OS `reduced_motion` detection (`SPI_GETCLIENTAREAANIMATION` + `Ctrl+Shift+M`), and optional procedural synth audio off by default (`--features audio`, `+0.4–0.6 MiB`).
6. **Why Tauri v2 is out:** `downloadBootstrapper` requires internet on target laptops; `offlineInstaller` balloons to **`~135–145 MiB`** for a `6.02 MiB` tool.

---

## 4. Ranked Recommendation — Which One to Build First?

1. **`#1` — `C // PRESS` *(Best Overall Ship Choice)***  
   Unbeatable **originality × print-sharp Rust fidelity × speed-to-ship (~2.0 days)**. Literally *nobody* else has built a Swiss 2-ink risograph boarding-pass installer with a physical rubber-stamp slam and a perforated tear-off token voucher. It avoids dark-mode tech clichés completely, drops to **`~1.1 ms` CPU/frame**, works flawlessly with `reduced_motion` (looks like crisp print even still), and fits **either** `eframe`/`glow` (`~7.1–7.8 MiB`) or zero-GPU `winit + tiny-skia` (`~4.4–5.0 MiB`) without compromise.
2. **`#2` — `A // CARTRIDGE` *(Strongest Physical Toy Feel)***  
   If the Master prefers a classic tactile hardware object over print ephemera, `CARTRIDGE` delivers absurd instant delight (ROM *clack* + recoil + CTS red DIP toggles + CRT phosphor sweep + ejected keycard) at **~2.5 days** and **9.5/10** Rust fidelity — low risk, rock-solid on every display.
3. **`#3` — `D // FORGE` *(Highest Viral / "Screen-Share Wow" Ceiling)***  
   The standby → ignited isometric core transformation and *Into the Breach* hover delta bars look *extraordinary* when showing off `antico` to others. Pay the extra **+2 days** (~4.0–5.0 d total) and bake the 5 tower layers as transparent PNG sprites only if the theatrical RPG builder fantasy is worth the extra layout/asset work.
4. **`#4` — `B // FLIGHT DECK` *(Best Live-Ops Telemetry Aesthetic)***  
   Gorgeous ATC/Eurorack craft and the coolest persistent post-install visual (live RTT-synced radar sweep), plus genuine interactive patch-cable joy. Ranked #4 purely on **pragmatism**: dense micro-legends and Bézier cable hit-testing demand **~3.5 days** of polish and a slightly larger `~1.8 ms` frame budget for an installer most users spend 20 seconds in — though its live radar + flight strip would be an **insane** future direction for the persistent `/ui` fleet console!
