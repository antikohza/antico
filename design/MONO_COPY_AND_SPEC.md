# `antico` — Minimal Monochrome Installer Copy Deck & Design Spec

> Pure black-and-white. Zero color accents. Zero tech jargon. Two clicks from open to done (`Set it up` → `Done`).

---

## 1. Voice & Copy Rules

**Tone:** Chill, warm, reassuring, plain English. Like a sharp, calm friend sitting next to you setting up your laptop — friendly `"bro"` energy where it feels natural, never cringe, never loud, never corporate.

**Hard Banned Words (NEVER appear in any visible UI text, tooltip, button, or error):**
`Tailscale`, `daemon`, `ACL`, `icacls`, `port 8765`, `bearer token`, `SHA-256`, `WireGuard`, `TLS`, `HTTPS`, `JSON`, `MCP`, `CLI`, `PowerShell`, `arbitrary paths`, `elevated`, `subprocess`, `hex`, `CSPRNG`, `endpoint`, `config`, `service`, `socket`, `firewall`, `registry`, `token`, `auth`, `allowlist`, `node`, `ID`, `hash`, `binary`, `payload`, `admin`, `SSH`, `URL`, `API`, `localhost`, `127.0.0.1`, `heartbeat`.

### Plain-English Concept Map

| Internal Concept | User-Facing Copy | Example Value |
| --- | --- | --- |
| Node ID | `Laptop name` | `spain-1` |
| Workspaces | `Folders I can open` | `work`, `exports`, `+ Pick another folder` |
| AC sleep lock | `Keep it awake when plugged in` | Toggle ON (default) |
| Auth / allowlist | `Only let my boss connect` | Toggle ON (default) |
| Bearer token | `Secret code` | `9f4c ···· a81e` |
| `/ui` live console | `Open live view` | Quiet text link on Step 03 |
| Shareable address | `Copy link` | Secondary copy button on Step 03 |
| Setup progress (4 stages) | Human-readable status lines | See Step 02 below |

---

## 2. Verbatim UI Copy Deck (3 Screens)

> **`@mono-art`: Use every string inside backticks below verbatim.**

### Shared Chrome (All 3 Screens)

- **Wordmark:** `antico` (paired with minimal B&W interlocking two-circle `mono_mark.svg`)
- **Theme toggle:** Icon-only `sun` (shown in Dark Mode to switch to Light) / `moon` (shown in Light Mode to switch to Dark) — tooltip/aria-label: `Switch to light` / `Switch to dark`
- **Window controls:** Minimal monochrome minimize (`−`) and close (`×`) glyphs (no traffic-light red/yellow/green dots — strictly B&W!)
- **Step indicator:** Minimal 3-segment dot/bar rail (active `#0A0A0A` / `#FAFAFA`, inactive `#D4D4D4` / `#333333`) with optional quiet counter `1 / 3`, `2 / 3`, `3 / 3`

---

### Screen 01 — Setup (`1 / 3`)

| Slot | Verbatim Copy |
| --- | --- |
| Headline | `Yo, let's link this laptop` |
| Subheadline | `Two clicks and you're done. Nothing weird gets shared.` |
| Field 1 label | `Laptop name` |
| Field 1 input value | `spain-1` |
| Field 1 helper (optional/quiet) | `Easy name so your boss spots your laptop.` |
| Field 2 label | `Folders I can open` |
| Field 2 chip 1 | `work` |
| Field 2 chip 2 | `exports` |
| Field 2 add chip | `+ Pick another folder` |
| Toggle row 1 label | `Keep it awake when plugged in` |
| Toggle row 1 state | `ON` (solid ink track) |
| Toggle row 2 label | `Only let my boss connect` |
| Toggle row 2 state | `ON` (solid ink track) |
| Primary button | `Set it up` |
| Quiet footer note | `Takes about 10 seconds · Easy to undo anytime` |

---

### Screen 02 — Working (`2 / 3`)

| Slot | Verbatim Copy |
| --- | --- |
| Centerpiece mark | Interlocking two-circle `mono_mark.svg` (drawing together) |
| Headline | `Doing my thing…` |
| Subheadline | `Hang tight bro, takes like 10 seconds.` |
| Progress bar value | `72%` (quiet tabular numeral right-aligned below or above 2px bar) |
| Stage 1 (done) | `Unpacking the app` + monochrome checkmark icon |
| Stage 2 (done) | `Locking your stuff` + monochrome checkmark icon |
| Stage 3 (active) | `Connecting the private line` + monochrome active dot/spinner |
| Stage 4 (pending) | `Double-checking everything` + faint hollow circle |
| Quiet secondary action | `Cancel` |
| Quiet footer note | `Keep this window open for a sec.` |

*Optional alternate stage labels (if installer needs a 4th dynamic line on slow networks):* `Still working — almost there, bro.`

---

### Screen 03 — Done (`3 / 3`)

| Slot | Verbatim Copy |
| --- | --- |
| Headline | `You're all set, bro` |
| Subheadline | `Send the secret code to your boss and you're good to go.` |
| Keycard top-left | `spain-1` |
| Keycard top-right | `● Ready` (solid monochrome dot + `Ready` — zero green!) |
| Keycard field label | `Secret code` |
| Keycard value (masked) | `9f4c ···· a81e` |
| Keycard reveal toggle | `Show` (toggles to `Hide` when revealed) |
| Keycard helper | `Shown once. Save it or send it straight over.` |
| Copy button 1 (default / active) | `Copy secret code` / `Copied` |
| Copy button 2 (default / active) | `Copy link` / `Copied` |
| Quiet text link | `Open live view` |
| Primary button | `Done` |

---

## 3. Error & Edge-State Copy Deck

All error states stay strictly monochrome (sharp border weight change or crisp outline triangle/alert icon — **no red, amber, or yellow**).

| State | Headline | Body | Primary CTA | Secondary CTA |
| --- | --- | --- | --- | --- |
| **Offline / no internet** | `No internet right now` | `Looks like Wi-Fi took a nap. Reconnect and hit retry — we'll pick right back up.` | `Try again` | `Close` |
| **Permission denied** | `Need a quick OK from your laptop` | `Hit "Yes" when your laptop asks. We only touch the folders you picked.` | `Ask again` | `Close` |
| **Wrong / invalid laptop name** | `Try a simpler laptop name` | `Stick to lowercase letters, numbers, and dashes — like spain-1 or desk-mac.` | `Fix name` | — |
| **Name already taken** | `That name's already taken` | `Add a number or swap a word so your boss knows which laptop is which.` | `Fix name` | — |
| **Private line timed out** | `Almost there — line didn't catch` | `Everything else is ready, the private line just stalled. Give it one more shot.` | `Try again` | `Close` |
| **Cancelled by user** | `No stress, all stopped` | `Nothing half-finished was left behind. Run this again whenever you're ready.` | `Start over` | `Close` |
| **Clipboard copy fallback** | `Couldn't copy automatically` | `Click the secret code above and press Ctrl+C (or Cmd+C).` | `Got it` | — |

### Micro-Copy / Empty States

- **Empty folders list (if user removes both chips):** `Pick at least one folder so we know where to look.`
- **Hover tooltip on `Only let my boss connect`:** `Blocks everyone else from opening your laptop.`
- **Hover tooltip on `Keep it awake when plugged in`:** `Normal sleep rules stay the same when you unplug.`
- **Hover tooltip on `Open live view`:** `Opens a simple status page in your browser.`
- **Confirm cancel dialog:** Headline `Stop setting it up?` · Body `We'll clean up and put everything back how it was.` · Buttons `Keep going` / `Stop`

---

## 4. Pure Monochrome Design Token Spec

**Absolute rule:** Zero hue saturation anywhere (`R == G == B` on every single hex color, border, icon, SVG, and shadow). No green checkmarks, no red close dots, no amber warnings, no blue focus rings, no purple gradients.

### Light Mode Tokens

| Role | Token | Hex | Contrast vs Card (`#FFFFFF`) | Contrast vs Canvas (`#FAFAFA`) | WCAG Tier |
| --- | --- | --- | --- | --- | --- |
| Gallery backdrop (board sheet only) | `--backdrop` | `#EFEFEF` | — | — | non-text |
| App window canvas | `--bg` | `#FAFAFA` | — | — | surface |
| Elevated card / input / keycard | `--card` | `#FFFFFF` | — | — | surface |
| Subtle chip / row hover fill | `--surface-alt` | `#F4F4F4` | — | — | surface |
| Primary ink (headlines, input text, CTA fill) | `--ink` | `#0A0A0A` | `19.80:1` | `18.97:1` | **AAA** |
| Secondary ink (subheads, helper, inactive labels) | `--ink-muted` | `#525252` | `7.81:1` | `7.49:1` | **AAA** |
| Tertiary ink (pending step, placeholder, captions) | `--ink-subtle` | `#666666` | `5.74:1` | `5.50:1` | **AA** |
| Primary CTA text (on `#0A0A0A`) | `--cta-ink` | `#FFFFFF` | `19.80:1` | — | **AAA** |
| Primary CTA hover fill | `--cta-hover` | `#262626` | `15.13:1` (text) | — | **AAA** |
| Hairline divider / card border | `--border` | `#E5E5E5` | `1.26:1` | — | non-text |
| Control outline (chip/button border, toggle OFF) | `--border-strong` | `#D4D4D4` | `1.48:1` | — | non-text |
| Focus ring / active input border | `--focus` | `#0A0A0A` | `19.80:1` | `18.97:1` | **AAA** |

### Dark Mode Tokens

| Role | Token | Hex | Contrast vs Card (`#141414`) | Contrast vs Canvas (`#0A0A0A`) | WCAG Tier |
| --- | --- | --- | --- | --- | --- |
| Gallery backdrop (board sheet only) | `--backdrop` | `#050505` | — | — | non-text |
| App window canvas | `--bg` | `#0A0A0A` | — | — | surface |
| Elevated card / input / keycard | `--card` | `#141414` | — | — | surface |
| Subtle chip / row hover fill | `--surface-alt` | `#1A1A1A` | — | — | surface |
| Primary ink (headlines, input text, CTA fill) | `--ink` | `#FAFAFA` | `17.65:1` | `18.97:1` | **AAA** |
| Secondary ink (subheads, helper, inactive labels) | `--ink-muted` | `#A3A3A3` | `7.30:1` | `7.85:1` | **AAA** |
| Tertiary ink (pending step, placeholder, captions) | `--ink-subtle` | `#8A8A8A` | `5.34:1` | `5.73:1` | **AA** |
| Primary CTA text (on `#FAFAFA`) | `--cta-ink` | `#0A0A0A` | `18.97:1` | — | **AAA** |
| Primary CTA hover fill | `--cta-hover` | `#E5E5E5` | `15.72:1` (text) | — | **AAA** |
| Hairline divider / card border | `--border` | `#262626` | `1.22:1` | — | non-text |
| Control outline (chip/button border, toggle OFF) | `--border-strong` | `#3D3D3D` | — | — | non-text |
| Focus ring / active input border | `--focus` | `#FAFAFA` | `17.65:1` | `18.97:1` | **AAA** |

> **Contrast Guardrail:** Never use `#737373` for readable text in Dark Mode — against `#141414` it measures `3.89:1` (fails AA `4.5:1`). Use `#8A8A8A` (`5.34:1`) as the lowest-contrast text color on dark surfaces and `#666666` (`5.50:1`) as the lowest on light surfaces. All primary and secondary text hits **AAA (`>= 7.3:1`)** in both modes.

---

## 5. Typography, Spacing & Component Geometry

### Font Stack
- **Primary UI & Display:** `Geist` (fallback: `IBM Plex Sans`, `Inter`, system sans)
- **Secret code / laptop slug:** `Geist Mono` (fallback: `IBM Plex Mono`, monospace) with `tabular-nums`

### Type Scale (Tight, Sculptural, Quiet)

| Element | Size | Weight | Tracking | Line Height |
| --- | --- | --- | --- | --- |
| Wordmark (`antico`) | `14px` | `600` (SemiBold) | `-0.02em` | `1.0` |
| Screen headline | `28px` | `600` (SemiBold) | `-0.035em` | `1.15` |
| Subheadline | `14px` | `400` (Regular) | `-0.005em` | `1.45` |
| Field label / toggle label | `13px` | `500` (Medium) | `-0.01em` | `1.3` |
| Input text / chip text / stage row | `14px` | `400–500` | `-0.01em` | `1.3` |
| Secret code display | `16px` | `500` (Medium) | `+0.04em` | `1.2` |
| Primary button label | `14px` | `500` (Medium) | `-0.01em` | `1.0` |
| Secondary button / quiet link | `13px` | `500` (Medium) | `-0.005em` | `1.0` |
| Micro helper / footer / percentage | `12px` | `400` (Regular) | `0` | `1.4` |

*(Minimum readable font size across all screens: `12px` — zero sub-11px micro-labels so `openpencil lint` stays super clean and every laptop DPI stays legible.)*

### Window & Spacing Grid
- **Window frame:** `580 × 500 px` (or `600 × 500 px` — identical footprint across all 3 steps so nothing jumps when advancing!)
- **Window corner radius:** `16px`
- **Window outer border:** `1px solid --border` (plus ultra-subtle monochrome drop shadow on Light gallery sheet: `0 24px 64px rgba(0, 0, 0, 0.08)`, `0 1px 2px rgba(0, 0, 0, 0.04)`; on Dark sheet: `0 24px 64px rgba(0, 0, 0, 0.60)` with `1px solid #262626` rim)
- **Inner horizontal padding:** `40px`
- **Header height:** `52px` (subtle `1px` bottom hairline or clean borderless top with generous vertical rhythm)
- **Primary vertical stack gap:** `20px` between major sections, `8px` between label and control
- **Component radii:**
  - Inputs, keycard, toggle rows: `10px`
  - Buttons: `10px` (primary height `44px`, secondary copy buttons height `40px`)
  - Folder chips: `999px` pill or `8px` soft rect (height `30px`, `1px` `--border`)
  - Progress bar: `2px` height, `999px` cap, full width of centered `360px` column
  - Toggle switches: `36 × 20 px` pill track, `16px` circular thumb, `2px` inset

### Iconography & Brand Mark
- **`mono_mark.svg`:** Two interlocking minimal rounded circles / capsule link in pure monochrome (`1.75px` stroke, `--ink`).
  - Header size: `18 × 18 px`
  - Step 02 centerpiece: `64 × 64 px` (or `72 × 72 px`) — quiet architectural focal point
- **UI icons:** Thin `1.5px` stroke monochrome line icons only (`sun`, `moon`, `check`, `copy`, `eye`, `eye-off`, `folder-plus`, `arrow-up-right`, `minus`, `x`, `alert-circle`). Zero filled colorful badges, zero emoji.

### Motion Notes (for Rust / Implementation)
- Screen transitions: `180ms` cubic-bezier `(0.2, 0, 0, 1)` gentle crossfade + `6px` vertical settle (zero bounce).
- Step 02 interlocking circles: subtle slow horizontal convergence tied to percentage (`0%` separated `10px` → `100%` cleanly interlocked).
- Copy button confirmation: instant label swap `Copy secret code` → `Copied` with check icon for `1.6s`.
- Theme toggle: instant pure token swap (zero flash, zero muddy transition).
- Error states: crisp `1px` `--ink` border pulse/highlight, zero shaking, zero color shift.
