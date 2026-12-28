#!/usr/bin/env python3
"""Generate OpenPencil JSX for Concept C — PRESS (Swiss Risograph Boarding Pass)."""
import re
from pathlib import Path

OUT_DIR = Path("/Users/kohza/Documents/Antimatter/antico/design/jsx")
OUT_DIR.mkdir(parents=True, exist_ok=True)
OUT_JSX = OUT_DIR / "concept_c_press.jsx"

# Strict two-ink risograph palette + warm newsprint stock
MAT = "#D8D0C1"          # Archival drafting table mat
MAT_LINE = "#C2B9A8"     # Subtle drafting table tick lines
PAPER = "#F6F1E7"        # Sun-bleached warm newsprint stock
STUB_PAPER = "#ECE5D6"   # Slightly toned stock for tear-off stub
CARBON = "#111111"       # Raw carbon key ink
MUTED = "#555049"        # Secondary metadata ink
COBALT = "#1638A6"       # Ink 1 — Deep Cobalt (8.67:1 on paper)
COBALT_TINT = "#DCE2F2"  # Flat 14% cobalt screen tint
CORAL = "#E8432E"        # Ink 2 — Vivid Fluorescent Coral-Tomato (graphic marks & stamp)
CORAL_INK = "#BD2B19"    # Ink 2 — Deep Saturated Tomato for AA text/ribbons (5.29:1 on paper)
CORAL_TINT = "#F9DDD8"   # Flat 14% coral screen tint
OVERPRINT = "#4B1E46"    # Flat visual cobalt+coral overprint swatch
SHADOW_MAT = "#B8B0A1"   # Crisp hard cardstock offset shadow

FONT_DISPLAY = "Bricolage Grotesque"
FONT_GROTESK = "Space Grotesk"
FONT_MONO = "Space Mono"


def barcode_rects(x0: float, y0: float, height: float, pattern: list[int], gap: float = 2.0, color: str = CARBON) -> str:
    """Emit crisp pure-rectangle barcode bars."""
    parts = []
    cx = x0
    for i, w in enumerate(pattern):
        if i % 2 == 0:
            parts.append(f'<Rectangle name="Bar{i}" x={{{cx:.1f}}} y={{{y0:.1f}}} w={{{w}}} h={{{height}}} bg="{color}" />')
        cx += w + (0.0 if gap == 0 else 0.0)
    return "\n        ".join(parts)


def reg_mark(name: str, cx: float, cy: float, color: str = CARBON, size: float = 14.0) -> str:
    """Swiss printer's registration bullseye (+ and circle)."""
    r = size * 0.34
    half = size * 0.5
    return (
        f'<Frame name="{name}" position="absolute" x={{{cx - half:.1f}}} y={{{cy - half:.1f}}} w={{{size}}} h={{{size}}}>'
        f'<Ellipse name="{name}Ring" x={{{half - r:.1f}}} y={{{half - r:.1f}}} w={{{r * 2:.1f}}} h={{{r * 2:.1f}}} stroke="{color}" strokeWidth={{0.9}} />'
        f'<Line name="{name}H" x={{0}} y={{{half:.1f}}} w={{{size}}} h={{0}} stroke="{color}" strokeWidth={{0.9}} />'
        f'<Line name="{name}V" x={{{half:.1f}}} y={{0}} w={{0}} h={{{size}}} stroke="{color}" strokeWidth={{0.9}} />'
        f'</Frame>'
    )


def crop_marks(prefix: str, x: float, y: float, w: float, h: float, color: str = "#6B645A") -> str:
    """Corner printer crop marks on drafting mat outside a ticket card."""
    off = 6
    ln = 12
    return "\n    ".join([
        # Top-left
        f'<Line name="{prefix}CropTLH" x={{{x - off - ln}}} y={{{y}}} w={{{ln}}} h={{0}} stroke="{color}" strokeWidth={{1}} />',
        f'<Line name="{prefix}CropTLV" x={{{x}}} y={{{y - off - ln}}} w={{0}} h={{{ln}}} stroke="{color}" strokeWidth={{1}} />',
        # Top-right
        f'<Line name="{prefix}CropTRH" x={{{x + w + off}}} y={{{y}}} w={{{ln}}} h={{0}} stroke="{color}" strokeWidth={{1}} />',
        f'<Line name="{prefix}CropTRV" x={{{x + w}}} y={{{y - off - ln}}} w={{0}} h={{{ln}}} stroke="{color}" strokeWidth={{1}} />',
        # Bottom-left
        f'<Line name="{prefix}CropBLH" x={{{x - off - ln}}} y={{{y + h}}} w={{{ln}}} h={{0}} stroke="{color}" strokeWidth={{1}} />',
        f'<Line name="{prefix}CropBLV" x={{{x}}} y={{{y + h + off}}} w={{0}} h={{{ln}}} stroke="{color}" strokeWidth={{1}} />',
        # Bottom-right
        f'<Line name="{prefix}CropBRH" x={{{x + w + off}}} y={{{y + h}}} w={{{ln}}} h={{0}} stroke="{color}" strokeWidth={{1}} />',
        f'<Line name="{prefix}CropBRV" x={{{x + w}}} y={{{y + h + off}}} w={{0}} h={{{ln}}} stroke="{color}" strokeWidth={{1}} />',
    ])


def perf_dots(name: str, x: float, y_start: float, y_end: float, step: float = 14.0, r: float = 2.0) -> str:
    """Vertical punched perforation dots along a tear seam."""
    out = []
    cy = y_start
    idx = 0
    while cy <= y_end:
        out.append(f'<Rectangle name="{name}{idx}" position="absolute" x={{{x - 0.75:.1f}}} y={{{cy:.1f}}} w={{1.5}} h={{6.5}} bg="{CARBON}" />')
        cy += step
        idx += 1
    return "\n      ".join(out)


def serrated_edge_right(name: str, x: float, y_start: float, y_end: float, tooth: float = 10.0, depth: float = 5.0, fill: str = PAPER) -> str:
    """Crisp torn paper zigzag edge on the right side of a ticket."""
    pts = [f"M0 0"]
    cy = 0.0
    total = y_end - y_start
    while cy + tooth <= total + 0.01:
        pts.append(f"L{depth:.1f} {cy + tooth * 0.5:.1f}")
        pts.append(f"L0 {cy + tooth:.1f}")
        cy += tooth
    pts.append("Z")
    d = " ".join(pts)
    return f'<Vector name="{name}" position="absolute" x={{{x:.1f}}} y={{{y_start:.1f}}} w={{{depth:.1f}}} h={{{total:.1f}}} d="{d}" bg="{fill}" stroke="{CARBON}" strokeWidth={{1}} />'


def serrated_edge_left(name: str, x: float, y_start: float, y_end: float, tooth: float = 10.0, depth: float = 5.0, fill: str = STUB_PAPER) -> str:
    """Crisp torn paper zigzag edge on the left side of a detached stub."""
    pts = [f"M{depth:.1f} 0"]
    cy = 0.0
    total = y_end - y_start
    while cy + tooth <= total + 0.01:
        pts.append(f"L0 {cy + tooth * 0.5:.1f}")
        pts.append(f"L{depth:.1f} {cy + tooth:.1f}")
        cy += tooth
    pts.append("Z")
    d = " ".join(pts)
    return f'<Vector name="{name}" position="absolute" x={{{x:.1f}}} y={{{y_start:.1f}}} w={{{depth:.1f}}} h={{{total:.1f}}} d="{d}" bg="{fill}" stroke="{CARBON}" strokeWidth={{1}} />'


# Crisp deterministic barcode bar/space width patterns
BAR_MAIN_1 = [4, 2, 2, 3, 6, 2, 2, 4, 2, 2, 5, 3, 2, 2, 4, 2, 3, 2, 6, 2, 2, 3, 2, 4, 5, 2, 2, 2, 3, 4, 2, 2, 6, 2, 2, 3, 4, 2, 2, 2, 5, 2, 2, 4, 3, 2, 2, 2, 4, 2, 6, 2, 2, 3, 2, 2, 4, 2, 3, 2, 5, 2, 2, 3, 2, 4, 2, 2, 6]
BAR_MAIN_2 = [3, 2, 5, 2, 2, 3, 4, 2, 2, 2, 6, 2, 3, 2, 2, 4, 5, 2, 2, 2, 4, 3, 2, 2, 6, 2, 2, 3, 2, 4, 4, 2, 2, 2, 5, 2, 2, 3, 4, 2, 3, 2, 6, 2, 2, 2, 4, 2, 5, 2, 2, 3, 2, 2, 4, 2, 2, 3, 6]
BAR_STUB = [3, 2, 2, 2, 5, 2, 2, 3, 4, 2, 2, 2, 3, 3, 6, 2, 2, 2, 4, 2, 2, 3, 5, 2, 2, 2, 3, 2, 4, 2, 2, 3, 6, 2, 2, 2, 4, 2, 3, 2, 5, 2, 2, 3, 2, 2, 4]
BAR_VOUCH = [4, 2, 2, 2, 3, 3, 5, 2, 2, 2, 4, 2, 6, 2, 2, 3, 2, 2, 5, 2, 2, 4, 3, 2, 4, 2, 2, 2, 6, 2, 2, 3, 2, 2, 5, 2, 3, 2, 4, 2, 2, 2, 4]

# Manifest rows helper for Screen 02
CHECKLIST = [
    ("01", "SHA-256", "BINARY INTEGRITY MATCH · 6.02 MiB", "VERIFIED", COBALT, False),
    ("02", "TOKEN 64-HEX", "CSPRNG 256-BIT BEARER ISSUED", "ISSUED", CARBON, False),
    ("03", "ACL LOCK", "OWNER-ONLY DACL APPLIED · NT AUTHORITY", "0600 EQ", CARBON, False),
    ("04", "TLS SERVE", "LOOPBACK CERTIFICATE · 127.0.0.1", "ACTIVE", COBALT, False),
    ("05", "DAEMON", "BACKGROUND SERVICE · AUTO-START", "PID 4812", CARBON, False),
    ("06", "HEALTH 14ms", "GET /healthz · HTTP 200 OK · 30 TOOLS", "14 ms", CORAL_INK, True),
]

checklist_jsx = []
for idx, (num, title, spec, result, res_color, highlight) in enumerate(CHECKLIST):
    row_bg = CORAL_TINT if highlight else PAPER
    sq_color = CORAL if highlight else COBALT
    line_bottom = 0 if idx == len(CHECKLIST) - 1 else 1
    checklist_jsx.append(f"""
        <Frame name="CheckRow{num}" w={{650}} h={{50}} flex="row" items="center" bg="{row_bg}" stroke="{CARBON}" strokeWeights={{{{ top: 0, right: 0, bottom: {line_bottom}, left: 0 }}}}>
          <Frame name="CheckNum{num}" w={{52}} h={{50}} flex="row" justify="center" items="center" gap={{6}} stroke="{CARBON}" strokeWeights={{{{ top: 0, right: 1, bottom: 0, left: 0 }}}}>
            <Rectangle name="CheckBox{num}" w={{9}} h={{9}} bg="{sq_color}" />
            <Text name="CheckIdx{num}" font="{FONT_MONO}" size={{11}} weight="bold" color="{MUTED}" fontFeatures={{{{ tnum: true }}}}>{num}</Text>
          </Frame>
          <Frame name="CheckName{num}" w={{154}} h={{50}} flex="row" items="center" pl={{14}} pr={{8}} stroke="{CARBON}" strokeWeights={{{{ top: 0, right: 1, bottom: 0, left: 0 }}}}>
            <Text name="CheckTitle{num}" font="{FONT_GROTESK}" size={{13.5}} weight="bold" color="{CARBON}" letterSpacing={{0.3}}>{title}</Text>
          </Frame>
          <Frame name="CheckSpec{num}" w={{314}} h={{50}} flex="row" items="center" pl={{14}} pr={{10}} stroke="{CARBON}" strokeWeights={{{{ top: 0, right: 1, bottom: 0, left: 0 }}}}>
            <Text name="CheckDesc{num}" font="{FONT_MONO}" size={{10}} color="{'#8D2A1D' if highlight else MUTED}" letterSpacing={{0.2}}>{spec}</Text>
          </Frame>
          <Frame name="CheckRes{num}" w={{130}} h={{50}} flex="row" justify="end" items="center" pr={{18}}>
            <Text name="CheckVal{num}" font="{FONT_MONO}" size={{12}} weight="bold" color="{res_color}" letterSpacing={{0.5}} fontFeatures={{{{ tnum: true }}}}>{result}</Text>
          </Frame>
        </Frame>""")

# Scissor vector icon (crisp Swiss line art)
SCISSOR_SVG = """<Vector name="ScissorLeftLoop" position="absolute" x={2} y={1} w={7} h={7} d="M3.5 0.5 A3 3 0 1 1 3.49 0.5 Z" stroke="#E8432E" strokeWidth={1.4} />
        <Vector name="ScissorRightLoop" position="absolute" x={11} y={1} w={7} h={7} d="M3.5 0.5 A3 3 0 1 1 3.49 0.5 Z" stroke="#E8432E" strokeWidth={1.4} />
        <Vector name="ScissorBlade1" position="absolute" x={5} y={7} w={10} h={13} d="M0 0 L8.5 12" stroke="#111111" strokeWidth={1.4} strokeCap="round" />
        <Vector name="ScissorBlade2" position="absolute" x={5} y={7} w={10} h={13} d="M9.5 0 L1 12" stroke="#111111" strokeWidth={1.4} strokeCap="round" />"""

jsx = f"""<Frame name="ConceptC_Press_Showcase" w={{1920}} h={{700}} bg="{MAT}" overflow="hidden">
  <!-- Drafting table edge guide marks -->
  <Line name="MatTopRule" x={{28}} y={{31}} w={{1864}} h={{0}} stroke="{MAT_LINE}" strokeWidth={{1}} />
  <Line name="MatBotRule" x={{28}} y={{669}} w={{1864}} h={{0}} stroke="{MAT_LINE}" strokeWidth={{1}} />

  <!-- Top drafting sheet captions -->
  <Frame name="CaptionLeft" position="absolute" x={{28}} y={{10}} w={{920}} h={{18}} flex="row" justify="between" items="center" pr={{12}}>
    <Text font="{FONT_MONO}" size={{10}} weight="bold" color="{CARBON}" letterSpacing={{0.9}}>PRESS // 01 — DRAFTING THE PASS</Text>
    <Text font="{FONT_MONO}" size={{9.5}} color="{MUTED}" letterSpacing={{0.5}}>FORM AT-01 · 2-INK RISO</Text>
  </Frame>
  <Frame name="CaptionRight" position="absolute" x={{972}} y={{10}} w={{920}} h={{18}} flex="row" justify="between" items="center">
    <Text font="{FONT_MONO}" size={{10}} weight="bold" color="{CARBON}" letterSpacing={{0.9}}>PRESS // 02 — COMMISSIONED</Text>
    <Text font="{FONT_MONO}" size={{9.5}} color="{MUTED}" letterSpacing={{0.6}}>PERFORATION SEPARATED  ·  STAMPED SPAIN-1</Text>
  </Frame>

  <!-- Corner printer crop marks on drafting mat -->
  {crop_marks("S1", 28, 40, 920, 620)}
  {crop_marks("S2", 972, 40, 650, 620)}

  <!-- Hard cardstock offset shadows -->
  <Rectangle name="S1Shadow" position="absolute" x={{35}} y={{47}} w={{920}} h={{620}} bg="{SHADOW_MAT}" />
  <Rectangle name="S2MainShadow" position="absolute" x={{979}} y={{47}} w={{650}} h={{620}} bg="{SHADOW_MAT}" />

  <!-- ================================================================== -->
  <!-- SCREEN 01 — DRAFTING THE PASS (920 x 620)                          -->
  <!-- ================================================================== -->
  <Frame name="Screen01_DraftingPass" position="absolute" x={{28}} y={{40}} w={{920}} h={{620}} bg="{PAPER}" stroke="{CARBON}" strokeWidth={{1.5}} overflow="hidden">

    <!-- LEFT MAIN TICKET BODY (670 x 620) -->
    <Frame name="S1MainBody" position="absolute" x={{0}} y={{0}} w={{670}} h={{620}} bg="{PAPER}" overflow="hidden">

      <!-- Top Cobalt Band -->
      <Frame name="S1TopBand" position="absolute" x={{0}} y={{0}} w={{670}} h={{36}} bg="{COBALT}" flex="row" justify="between" items="center" px={{22}}>
        <Text font="{FONT_MONO}" size={{10.5}} weight="bold" color="{PAPER}" letterSpacing={{1.4}}>EXPRESS COMMISSIONING PASS</Text>
        <Text font="{FONT_MONO}" size={{9.5}} color="#DCE2F2" letterSpacing={{0.8}} fontFeatures={{{{ tnum: true }}}}>SERIES IV  ·  NO. 00419  ·  2026-12-28</Text>
      </Frame>

      <!-- Masthead Block with Giant Bled '01' -->
      <Frame name="S1Masthead" position="absolute" x={{0}} y={{36}} w={{670}} h={{140}} bg="{PAPER}" overflow="hidden" stroke="{CARBON}" strokeWeights={{{{ top: 0, right: 0, bottom: 2, left: 0 }}}}>
        <!-- Oversized bled Swiss index numeral 01 -->
        <Text name="S1BledIndex" position="absolute" x={{452}} y={{-28}} font="{FONT_DISPLAY}" size={{198}} weight="bold" color="{COBALT}" lineHeight="86%" letterSpacing={{-10}}>01</Text>
        <!-- Crisp corner registration mark inside masthead -->
        {reg_mark("S1MastReg", 22, 18, COBALT, 11)}
        <!-- Wordmark -->
        <Text name="S1Wordmark" position="absolute" x={{26}} y={{18}} font="{FONT_DISPLAY}" size={{72}} weight="bold" color="{CARBON}" lineHeight="90%" letterSpacing={{-3.4}}>antico</Text>
        <!-- Coral ink dot period -->
        <Ellipse name="S1WordDot" position="absolute" x={{234}} y={{69}} w={{14}} h={{14}} bg="{CORAL}" />
        <!-- Subcaption -->
        <Text name="S1Sub1" position="absolute" x={{28}} y={{95}} font="{FONT_MONO}" size={{10.5}} weight="bold" color="{CARBON}" letterSpacing={{1.1}}>WINDOWS HOST COMMISSIONING MANIFEST</Text>
        <Text name="S1Sub2" position="absolute" x={{28}} y={{113}} font="{FONT_MONO}" size={{9.5}} color="{MUTED}" letterSpacing={{0.5}}>CLASS: DESKTOP DAEMON  ·  30 TOOLS ARMED  ·  EDITION 0.1</Text>

        <!-- Priority Class Ink Stamp Box -->
        <Frame name="S1PriorityBox" position="absolute" x={{330}} y={{36}} w={{96}} h={{48}} bg="{PAPER}" stroke="{CORAL_INK}" strokeWidth={{2}} flex="col" justify="center" items="center" gap={{1}}>
          <Text font="{FONT_MONO}" size={{8.5}} weight="bold" color="{CORAL_INK}" letterSpacing={{1.5}}>PRIORITY</Text>
          <Text font="{FONT_GROTESK}" size={{15}} weight="bold" color="{CARBON}" letterSpacing={{1.0}}>LOCAL</Text>
        </Frame>
      </Frame>

      <!-- Route Header Strip (MAC-HUB -> SPAIN-1 | GATE 8765) -->
      <Frame name="S1RouteStrip" position="absolute" x={{0}} y={{176}} w={{670}} h={{108}} flex="row" stroke="{CARBON}" strokeWeights={{{{ top: 0, right: 0, bottom: 1.5, left: 0 }}}}>
        <Frame name="S1Origin" w={{194}} h={{108}} flex="col" justify="center" pl={{24}} gap={{3}}>
          <Text font="{FONT_MONO}" size={{9}} weight="bold" color="{MUTED}" letterSpacing={{1.2}}>FROM · ORIGIN</Text>
          <Text font="{FONT_GROTESK}" size={{32}} weight="bold" color="{COBALT}" letterSpacing={{-0.8}}>MAC-HUB</Text>
          <Text font="{FONT_MONO}" size={{8.5}} color="{MUTED}" letterSpacing={{0.6}}>ARM64 · OPERATOR</Text>
        </Frame>

        <Frame name="S1ArrowBox" w={{116}} h={{108}} flex="col" justify="center" items="center" gap={{5}}>
          <Text font="{FONT_MONO}" size={{8}} weight="bold" color="{CORAL_INK}" letterSpacing={{0.8}}>TLS 1.3 · DIRECT</Text>
          <Frame name="S1RouteArrow" w={{86}} h={{18}}>
            <Line name="S1ArrShaft" position="absolute" x={{0}} y={{9}} w={{78}} h={{0}} stroke="{CARBON}" strokeWidth={{2}} />
            <Vector name="S1ArrHead" position="absolute" x={{72}} y={{3}} w={{12}} h={{12}} d="M0 0 L12 6 L0 12 Z" bg="{CORAL}" />
            <Ellipse name="S1ArrOrigin" position="absolute" x={{0}} y={{5.5}} w={{7}} h={{7}} bg="{COBALT}" />
          </Frame>
          <Text font="{FONT_MONO}" size={{8}} color="{MUTED}" letterSpacing={{0.6}}>TAILSCALE MESH</Text>
        </Frame>

        <Frame name="S1Dest" w={{214}} h={{108}} flex="col" justify="center" pl={{16}} gap={{3}} stroke="{CARBON}" strokeWeights={{{{ top: 0, right: 1, bottom: 0, left: 0 }}}}>
          <Text font="{FONT_MONO}" size={{9}} weight="bold" color="{MUTED}" letterSpacing={{1.2}}>TO · DESTINATION</Text>
          <Text font="{FONT_GROTESK}" size={{32}} weight="bold" color="{CARBON}" letterSpacing={{-0.8}}>SPAIN-1</Text>
          <Text font="{FONT_MONO}" size={{8.5}} color="{MUTED}" letterSpacing={{0.6}}>WIN-GPU · AMD64</Text>
        </Frame>

        <Frame name="S1Gate" w={{146}} h={{108}} bg="{STUB_PAPER}" flex="col" justify="center" items="center" gap={{2}}>
          <Text font="{FONT_MONO}" size={{8.5}} weight="bold" color="{MUTED}" letterSpacing={{1.2}}>BERTH / PORT</Text>
          <Text font="{FONT_MONO}" size={{32}} weight="bold" color="{CORAL}" letterSpacing={{-0.5}} fontFeatures={{{{ tnum: true }}}}>8765</Text>
          <Text font="{FONT_MONO}" size={{8}} weight="bold" color="{CARBON}" letterSpacing={{0.8}}>LOOPBACK ONLY</Text>
        </Frame>
      </Frame>

      <!-- Ruled Manifest Grid (2x2 + full-width dispatch row) -->
      <Frame name="S1ManifestRow1" position="absolute" x={{0}} y={{284}} w={{670}} h={{74}} flex="row" stroke="{CARBON}" strokeWeights={{{{ top: 0, right: 0, bottom: 1, left: 0 }}}}>
        <Frame name="S1CellPassenger" w={{335}} h={{74}} flex="col" justify="center" pl={{24}} pr={{16}} gap={{2}} stroke="{CARBON}" strokeWeights={{{{ top: 0, right: 1, bottom: 0, left: 0 }}}}>
          <Text font="{FONT_MONO}" size={{8.5}} weight="bold" color="{MUTED}" letterSpacing={{1.2}}>PASSENGER / PRINCIPAL</Text>
          <Text font="{FONT_MONO}" size={{15.5}} weight="bold" color="{CARBON}">owner@company.com</Text>
          <Text font="{FONT_MONO}" size={{8.5}} color="{MUTED}">AUTHENTICATED OWNER · NO GUEST ACCESS</Text>
        </Frame>
        <Frame name="S1CellCargo" w={{335}} h={{74}} flex="col" justify="center" pl={{20}} pr={{16}} gap={{2}}>
          <Text font="{FONT_MONO}" size={{8.5}} weight="bold" color="{MUTED}" letterSpacing={{1.2}}>CARGO / WORKSPACE ROOTS</Text>
          <Text font="{FONT_MONO}" size={{15.5}} weight="bold" color="{CARBON}">C:\\work · exports</Text>
          <Text font="{FONT_MONO}" size={{8.5}} color="{MUTED}">SCOPED R/W ROOT · JAILED TRAVERSAL</Text>
        </Frame>
      </Frame>

      <Frame name="S1ManifestRow2" position="absolute" x={{0}} y={{358}} w={{670}} h={{74}} flex="row" stroke="{CARBON}" strokeWeights={{{{ top: 0, right: 0, bottom: 1, left: 0 }}}}>
        <Frame name="S1CellBerth" w={{335}} h={{74}} flex="col" justify="center" pl={{24}} pr={{16}} gap={{2}} stroke="{CARBON}" strokeWeights={{{{ top: 0, right: 1, bottom: 0, left: 0 }}}}>
          <Text font="{FONT_MONO}" size={{8.5}} weight="bold" color="{MUTED}" letterSpacing={{1.2}}>BERTH / BIND ADDRESS</Text>
          <Text font="{FONT_MONO}" size={{15.5}} weight="bold" color="{COBALT}" fontFeatures={{{{ tnum: true }}}}>127.0.0.1:8765</Text>
          <Text font="{FONT_MONO}" size={{8.5}} color="{MUTED}">HTTPS LOCAL · ZERO WAN EXPOSURE</Text>
        </Frame>
        <Frame name="S1CellPower" w={{335}} h={{74}} flex="col" justify="center" pl={{20}} pr={{16}} gap={{2}}>
          <Text font="{FONT_MONO}" size={{8.5}} weight="bold" color="{MUTED}" letterSpacing={{1.2}}>POWER / THERMAL LOCK</Text>
          <Frame flex="row" items="center" gap={{8}}>
            <Rectangle name="PowerDot" w={{9}} h={{9}} bg="{CORAL}" />
            <Text font="{FONT_MONO}" size={{15.5}} weight="bold" color="{CORAL_INK}">AC LOCKED</Text>
          </Frame>
          <Text font="{FONT_MONO}" size={{8.5}} color="{MUTED}">PERFBOOST 0x0 · 3.1 GHZ NOMINAL</Text>
        </Frame>
      </Frame>

      <!-- Full-width Dispatch Notice Band -->
      <Frame name="S1DispatchBand" position="absolute" x={{0}} y={{432}} w={{670}} h={{44}} bg="{COBALT_TINT}" flex="row" justify="between" items="center" px={{24}} stroke="{CARBON}" strokeWeights={{{{ top: 0, right: 0, bottom: 1.5, left: 0 }}}}>
        <Text font="{FONT_MONO}" size={{9.5}} weight="bold" color="{COBALT}" letterSpacing={{0.9}}>MANIFEST NOTE</Text>
        <Text font="{FONT_MONO}" size={{9.5}} color="{CARBON}" letterSpacing={{0.3}} fontFeatures={{{{ tnum: true }}}}>antico.exe (6.02 MiB · CRT-STATIC)  ·  SHA-256 ON SEAT  ·  MESH 100.64.0.10</Text>
      </Frame>

      <!-- Bottom Barcode & Risograph Proof Strip -->
      <Frame name="S1ProofStrip" position="absolute" x={{0}} y={{476}} w={{670}} h={{112}} flex="row" items="center">
        <Frame name="S1BarcodeBlock" w={{388}} h={{112}} flex="col" justify="center" pl={{24}} gap={{7}} stroke="{CARBON}" strokeWeights={{{{ top: 0, right: 1, bottom: 0, left: 0 }}}}>
          <Frame name="S1Barcode" w={{280}} h={{44}}>
            {barcode_rects(0, 0, 44, BAR_MAIN_1, color=CARBON)}
          </Frame>
          <Text font="{FONT_MONO}" size={{10}} weight="bold" color="{CARBON}" letterSpacing={{2.0}} fontFeatures={{{{ tnum: true }}}}>AT-2026-S1-9F4C-A81E-01</Text>
          <Text font="{FONT_MONO}" size={{8}} color="{MUTED}" letterSpacing={{0.9}}>FORM AT-01  ·  PRESENT AT COMMISSIONING GATE  ·  DO NOT FOLD</Text>
        </Frame>

        <Frame name="S1InkProof" w={{282}} h={{112}} flex="col" justify="center" pl={{22}} pr={{18}} gap={{8}}>
          <Frame flex="row" justify="between" items="center" w={{240}}>
            <Text font="{FONT_MONO}" size={{8.5}} weight="bold" color="{CARBON}" letterSpacing={{1.1}}>2-INK RISO PROOF</Text>
            {reg_mark("S1ProofReg", 232, 7, CARBON, 13)}
          </Frame>
          <Frame flex="row" gap={{6}} items="center">
            <Frame flex="col" items="center" gap={{3}}>
              <Rectangle name="SwCobalt" w={{48}} h={{22}} bg="{COBALT}" stroke="{CARBON}" strokeWidth={{0.8}} />
              <Text font="{FONT_MONO}" size={{7.5}} color="{MUTED}">COBALT</Text>
            </Frame>
            <Frame flex="col" items="center" gap={{3}}>
              <Rectangle name="SwCoral" w={{48}} h={{22}} bg="{CORAL}" stroke="{CARBON}" strokeWidth={{0.8}} />
              <Text font="{FONT_MONO}" size={{7.5}} color="{MUTED}">CORAL</Text>
            </Frame>
            <Frame flex="col" items="center" gap={{3}}>
              <Rectangle name="SwOver" w={{48}} h={{22}} bg="{OVERPRINT}" stroke="{CARBON}" strokeWidth={{0.8}} />
              <Text font="{FONT_MONO}" size={{7.5}} color="{MUTED}">OVERPRT</Text>
            </Frame>
            <Frame flex="col" items="center" gap={{3}}>
              <Rectangle name="SwKey" w={{48}} h={{22}} bg="{CARBON}" />
              <Text font="{FONT_MONO}" size={{7.5}} color="{MUTED}">KEY K</Text>
            </Frame>
          </Frame>
          <Text font="{FONT_MONO}" size={{8}} color="{MUTED}" letterSpacing={{0.5}}>REG ±0.5MM  ·  240GSM NEWSPRINT</Text>
        </Frame>
      </Frame>

      <!-- Bottom Carbon Strip -->
      <Frame name="S1BotBar" position="absolute" x={{0}} y={{588}} w={{670}} h={{32}} bg="{CARBON}" flex="row" justify="between" items="center" px={{24}}>
        <Text font="{FONT_MONO}" size={{8.5}} color="{PAPER}" letterSpacing={{1.0}}>ANTICO TRANSIT PRESS</Text>
        <Text font="{FONT_MONO}" size={{8.5}} color="#C8C1B4" letterSpacing={{0.8}}>VALID FOR ONE LOCAL COMMISSIONING</Text>
        <Text font="{FONT_MONO}" size={{8.5}} weight="bold" color="{CORAL}" letterSpacing={{0.8}}>SEQ 00419 / A</Text>
      </Frame>
    </Frame>

    <!-- RIGHT TEAR-OFF CONTROL STUB (250 x 620) -->
    <Frame name="S1ControlStub" position="absolute" x={{670}} y={{0}} w={{250}} h={{620}} bg="{STUB_PAPER}" overflow="hidden">
      <!-- Top Coral Ribbon -->
      <Frame name="S1StubTop" position="absolute" x={{0}} y={{0}} w={{250}} h={{36}} bg="{CORAL_INK}" flex="row" justify="center" items="center">
        <Text font="{FONT_MONO}" size={{9.5}} weight="bold" color="{PAPER}" letterSpacing={{1.2}}>CONTROL STUB · RETAIN</Text>
      </Frame>

      <!-- Stub Form Title -->
      <Frame name="S1StubHead" position="absolute" x={{0}} y={{36}} w={{250}} h={{68}} flex="col" justify="center" px={{20}} gap={{3}} stroke="{CARBON}" strokeWeights={{{{ top: 0, right: 0, bottom: 1.5, left: 0 }}}}>
        <Frame flex="row" justify="between" items="center" w={{210}}>
          <Text font="{FONT_GROTESK}" size={{15}} weight="bold" color="{CARBON}" letterSpacing={{0.4}}>FORM AT-01 / B</Text>
          <Rectangle name="StubTagDot" w={{10}} h={{10}} bg="{COBALT}" />
        </Frame>
        <Text font="{FONT_MONO}" size={{8.5}} color="{MUTED}" letterSpacing={{0.6}}>DETACH UPON COMMISSION</Text>
      </Frame>

      <!-- Compact Stub Summary Rows -->
      <Frame name="S1StubRows" position="absolute" x={{0}} y={{104}} w={{250}} h={{195}} flex="col">
        <Frame name="StR1" w={{250}} h={{39}} flex="row" justify="between" items="center" px={{20}} stroke="{CARBON}" strokeWeights={{{{ top: 0, right: 0, bottom: 1, left: 0 }}}}>
          <Text font="{FONT_MONO}" size={{8.5}} color="{MUTED}">DEST</Text>
          <Text font="{FONT_MONO}" size={{11}} weight="bold" color="{CARBON}">SPAIN-1</Text>
        </Frame>
        <Frame name="StR2" w={{250}} h={{39}} flex="row" justify="between" items="center" px={{20}} stroke="{CARBON}" strokeWeights={{{{ top: 0, right: 0, bottom: 1, left: 0 }}}}>
          <Text font="{FONT_MONO}" size={{8.5}} color="{MUTED}">BERTH</Text>
          <Text font="{FONT_MONO}" size={{10.5}} weight="bold" color="{COBALT}" fontFeatures={{{{ tnum: true }}}}>127.0.0.1:8765</Text>
        </Frame>
        <Frame name="StR3" w={{250}} h={{39}} flex="row" justify="between" items="center" px={{20}} stroke="{CARBON}" strokeWeights={{{{ top: 0, right: 0, bottom: 1, left: 0 }}}}>
          <Text font="{FONT_MONO}" size={{8.5}} color="{MUTED}">TOOLS</Text>
          <Text font="{FONT_MONO}" size={{11}} weight="bold" color="{CARBON}">30 ARMED</Text>
        </Frame>
        <Frame name="StR4" w={{250}} h={{39}} flex="row" justify="between" items="center" px={{20}} stroke="{CARBON}" strokeWeights={{{{ top: 0, right: 0, bottom: 1, left: 0 }}}}>
          <Text font="{FONT_MONO}" size={{8.5}} color="{MUTED}">PAYLOAD</Text>
          <Text font="{FONT_MONO}" size={{11}} weight="bold" color="{CARBON}" fontFeatures={{{{ tnum: true }}}}>6.02 MiB</Text>
        </Frame>
        <Frame name="StR5" w={{250}} h={{39}} flex="row" justify="between" items="center" px={{20}} bg="{CORAL_TINT}" stroke="{CARBON}" strokeWeights={{{{ top: 0, right: 0, bottom: 1.5, left: 0 }}}}>
          <Text font="{FONT_MONO}" size={{8.5}} weight="bold" color="{CARBON}">STATE</Text>
          <Text font="{FONT_MONO}" size={{9.5}} weight="bold" color="{CORAL_INK}" letterSpacing={{0.4}}>AWAITING PUNCH</Text>
        </Frame>
      </Frame>

      <!-- Ticket Punch Hole Target -->
      <Frame name="S1PunchZone" position="absolute" x={{0}} y={{299}} w={{250}} h={{114}} flex="col" justify="center" items="center" gap={{6}}>
        <Frame name="S1PunchTarget" w={{74}} h={{74}} rounded={{37}} bg="{PAPER}" stroke="{COBALT}" strokeWidth={{1.8}} strokeDash="5 4" flex="col" justify="center" items="center" gap={{1}}>
          <Text font="{FONT_MONO}" size={{9.5}} weight="bold" color="{COBALT}" letterSpacing={{1.0}}>PUNCH</Text>
          <Text font="{FONT_MONO}" size={{8.5}} color="{COBALT}" letterSpacing={{0.8}}>TARGET</Text>
        </Frame>
        <Text font="{FONT_MONO}" size={{7.5}} color="{MUTED}" letterSpacing={{0.9}}>STAMP SEALS &amp; DETACHES STUB</Text>
      </Frame>

      <!-- Chunky PROVISION Ticket-Punch Button with hard carbon offset shadow -->
      <Rectangle name="S1BtnShadow" position="absolute" x={{27}} y={{425}} w={{204}} h={{58}} bg="{CARBON}" />
      <Frame name="S1ProvisionBtn" position="absolute" x={{22}} y={{420}} w={{204}} h={{58}} bg="{CORAL_INK}" stroke="{CARBON}" strokeWidth={{2}} flex="row" justify="center" items="center" gap={{10}}>
        <Text name="S1ProvisionLabel" font="{FONT_DISPLAY}" size={{22}} weight="bold" color="{PAPER}" letterSpacing={{1.2}}>PROVISION</Text>
        <Vector name="BtnArrow" w={{11}} h={{13}} d="M0 0 L11 6.5 L0 13 Z" bg="{PAPER}" />
      </Frame>
      <Text name="S1BtnHint" position="absolute" x={{20}} y={{492}} w={{210}} font="{FONT_MONO}" size={{8.5}} color="{MUTED}" textAlign="center" letterSpacing={{0.7}}>CLICK OR PRESS [ENTER]</Text>

      <!-- Stub Mini Barcode -->
      <Frame name="S1StubBarcode" position="absolute" x={{22}} y={{524}} w={{206}} h={{52}} flex="col" items="center" gap={{5}}>
        <Frame name="S1StubBars" w={{180}} h={{28}}>
          {barcode_rects(0, 0, 28, BAR_STUB, color=CARBON)}
        </Frame>
        <Text font="{FONT_MONO}" size={{8.5}} weight="bold" color="{CARBON}" letterSpacing={{1.2}} fontFeatures={{{{ tnum: true }}}}>№ 00419 · STUB B</Text>
      </Frame>

      <!-- Bottom Cobalt Bar -->
      <Frame name="S1StubBot" position="absolute" x={{0}} y={{588}} w={{250}} h={{32}} bg="{COBALT}" flex="row" justify="center" items="center">
        <Text font="{FONT_MONO}" size={{8.5}} weight="bold" color="{PAPER}" letterSpacing={{1.2}}>TEAR ALONG LINE</Text>
      </Frame>
    </Frame>

    <!-- Vertical Perforation Seam + Scissor Mark + Top/Bottom Cutout Notches -->
    {perf_dots("S1Perf", 670, 18, 600, step=14)}
    <Ellipse name="S1NotchTop" position="absolute" x={{659}} y={{-11}} w={{22}} h={{22}} bg="{MAT}" stroke="{CARBON}" strokeWidth={{1.5}} />
    <Ellipse name="S1NotchBot" position="absolute" x={{659}} y={{609}} w={{22}} h={{22}} bg="{MAT}" stroke="{CARBON}" strokeWidth={{1.5}} />
    <!-- Scissor icon sitting on the perforation -->
    <Frame name="S1Scissors" position="absolute" x={{660}} y={{54}} w={{20}} h={{22}}>
      {SCISSOR_SVG}
    </Frame>
  </Frame>

  <!-- ================================================================== -->
  <!-- SCREEN 02 — COMMISSIONED (920 x 620, torn voucher stub separated!) -->
  <!-- ================================================================== -->
  <Frame name="Screen02_Commissioned" position="absolute" x={{972}} y={{40}} w={{920}} h={{620}} bg="{MAT}" overflow="visible">

    <!-- MAIN COMMISSIONED RECEIPT (650 x 620) -->
    <Frame name="S2MainTicket" position="absolute" x={{0}} y={{0}} w={{650}} h={{620}} bg="{PAPER}" stroke="{CARBON}" strokeWidth={{1.5}} overflow="hidden">
      <!-- Top Cobalt Band -->
      <Frame name="S2TopBand" position="absolute" x={{0}} y={{0}} w={{650}} h={{36}} bg="{COBALT}" flex="row" justify="between" items="center" px={{22}}>
        <Text font="{FONT_MONO}" size={{10.5}} weight="bold" color="{PAPER}" letterSpacing={{1.4}}>COMMISSIONING RECEIPT · VALIDATED</Text>
        <Text font="{FONT_MONO}" size={{9.5}} color="#DCE2F2" letterSpacing={{0.7}} fontFeatures={{{{ tnum: true }}}}>00:41:09 IST  ·  2026-12-28</Text>
      </Frame>

      <!-- Masthead with Giant Bled Cobalt '02' -->
      <Frame name="S2Masthead" position="absolute" x={{0}} y={{36}} w={{650}} h={{140}} bg="{PAPER}" overflow="hidden" stroke="{CARBON}" strokeWeights={{{{ top: 0, right: 0, bottom: 2, left: 0 }}}}>
        <!-- Oversized bled '02' matching Screen 01's '01' -->
        <Text name="S2BledIndex" position="absolute" x={{420}} y={{-28}} font="{FONT_DISPLAY}" size={{198}} weight="bold" color="{COBALT}" lineHeight="86%" letterSpacing={{-10}}>02</Text>
        {reg_mark("S2MastReg", 22, 18, CORAL, 11)}
        <Text name="S2Wordmark" position="absolute" x={{26}} y={{18}} font="{FONT_DISPLAY}" size={{64}} weight="bold" color="{CARBON}" lineHeight="90%" letterSpacing={{-3.0}}>antico</Text>
        <Ellipse name="S2WordDot" position="absolute" x={{210}} y={{64}} w={{12}} h={{12}} bg="{COBALT}" />
        <!-- Active Cobalt Host Tag -->
        <Frame name="S2ActiveTag" position="absolute" x={{236}} y={{48}} w={{146}} h={{26}} bg="{COBALT}" flex="row" justify="center" items="center" gap={{6}}>
          <Ellipse name="S2LiveDot" w={{7}} h={{7}} bg="{PAPER}" />
          <Text font="{FONT_MONO}" size={{9.5}} weight="bold" color="{PAPER}" letterSpacing={{0.9}}>SPAIN-1 · ONLINE</Text>
        </Frame>
        <Text name="S2Sub1" position="absolute" x={{28}} y={{92}} font="{FONT_MONO}" size={{10.5}} weight="bold" color="{CARBON}" letterSpacing={{1.0}}>TICKET PUNCHED  ·  6/6 CHECKS PASSED</Text>
        <Frame name="S2Sub2Row" position="absolute" x={{28}} y={{110}} w={{390}} h={{16}} flex="row" items="center" gap={{6}}>
          <Text font="{FONT_MONO}" size={{9.5}} color="{MUTED}" letterSpacing={{0.3}}>MAC-HUB</Text>
          <Vector name="S2SubArrow" w={{16}} h={{8}} d="M0 4 L12 4 M9 1 L13 4 L9 7" stroke="{CORAL_INK}" strokeWidth={{1.3}} strokeCap="round" strokeJoin="round" />
          <Text font="{FONT_MONO}" size={{9.5}} color="{MUTED}" letterSpacing={{0.3}}>SPAIN-1 (127.0.0.1:8765)  ·  AC LOCKED</Text>
        </Frame>
      </Frame>

      <!-- Ledger Column Headers -->
      <Frame name="S2ColHead" position="absolute" x={{0}} y={{176}} w={{650}} h={{24}} bg="{STUB_PAPER}" flex="row" items="center" stroke="{CARBON}" strokeWeights={{{{ top: 0, right: 0, bottom: 1, left: 0 }}}}>
        <Frame w={{52}} h={{24}} flex="row" justify="center" items="center" stroke="{CARBON}" strokeWeights={{{{ top: 0, right: 1, bottom: 0, left: 0 }}}}>
          <Text font="{FONT_MONO}" size={{8}} weight="bold" color="{MUTED}" letterSpacing={{0.8}}>#</Text>
        </Frame>
        <Frame w={{154}} h={{24}} flex="row" items="center" pl={{14}} stroke="{CARBON}" strokeWeights={{{{ top: 0, right: 1, bottom: 0, left: 0 }}}}>
          <Text font="{FONT_MONO}" size={{8}} weight="bold" color="{MUTED}" letterSpacing={{0.9}}>STAGE</Text>
        </Frame>
        <Frame w={{314}} h={{24}} flex="row" items="center" pl={{14}} stroke="{CARBON}" strokeWeights={{{{ top: 0, right: 1, bottom: 0, left: 0 }}}}>
          <Text font="{FONT_MONO}" size={{8}} weight="bold" color="{MUTED}" letterSpacing={{0.9}}>VERIFICATION DETAIL</Text>
        </Frame>
        <Frame w={{130}} h={{24}} flex="row" justify="end" items="center" pr={{18}}>
          <Text font="{FONT_MONO}" size={{8}} weight="bold" color="{MUTED}" letterSpacing={{0.9}}>STATUS</Text>
        </Frame>
      </Frame>

      <!-- 6-Row Receipt Checklist (6 x 50 = 300px) -->
      <Frame name="S2Checklist" position="absolute" x={{0}} y={{200}} w={{650}} h={{300}} flex="col" stroke="{CARBON}" strokeWeights={{{{ top: 0, right: 0, bottom: 1.5, left: 0 }}}}>
        {"".join(checklist_jsx)}
      </Frame>

      <!-- Verification Footer Strip -->
      <Frame name="S2FootProof" position="absolute" x={{0}} y={{500}} w={{650}} h={{88}} flex="row" items="center">
        <Frame name="S2PunchLeft" w={{308}} h={{88}} flex="row" items="center" pl={{22}} gap={{16}} stroke="{CARBON}" strokeWeights={{{{ top: 0, right: 1, bottom: 0, left: 0 }}}}>
          <!-- Physically punched-out hole! -->
          <Ellipse name="S2PunchedHole" w={{38}} h={{38}} bg="{MAT}" stroke="{CARBON}" strokeWidth={{1.5}} />
          <Frame flex="col" gap={{3}}>
            <Text font="{FONT_MONO}" size={{9.5}} weight="bold" color="{CARBON}" letterSpacing={{0.9}}>RECEIPT NO. 00419-V</Text>
            <Text font="{FONT_MONO}" size={{8.5}} color="{MUTED}">30 TOOLS ARMED  ·  0 ERRORS</Text>
            <Frame flex="row" items="center" gap={{6}}>
              <Text font="{FONT_MONO}" size={{8.5}} weight="bold" color="{CORAL_INK}" letterSpacing={{0.6}}>STUB B DETACHED</Text>
              <Vector name="DetachArrow" w={{16}} h={{8}} d="M0 4 L12 4 M9 1 L13 4 L9 7" stroke="{CORAL_INK}" strokeWidth={{1.4}} strokeCap="round" strokeJoin="round" />
            </Frame>
          </Frame>
        </Frame>
        <Frame name="S2BarcodeRight" w={{342}} h={{88}} flex="col" justify="center" pl={{22}} gap={{6}}>
          <Frame name="S2Barcode" w={{252}} h={{36}}>
            {barcode_rects(0, 0, 36, BAR_MAIN_2, color=CARBON)}
          </Frame>
          <Text font="{FONT_MONO}" size={{9}} weight="bold" color="{CARBON}" letterSpacing={{1.5}} fontFeatures={{{{ tnum: true }}}}>AT-2026-S1-COMMISSIONED</Text>
        </Frame>
      </Frame>

      <!-- Bottom Carbon Strip -->
      <Frame name="S2BotBar" position="absolute" x={{0}} y={{588}} w={{650}} h={{32}} bg="{CARBON}" flex="row" justify="between" items="center" px={{22}}>
        <Text font="{FONT_MONO}" size={{8.5}} color="{PAPER}" letterSpacing={{1.0}}>HOST: SPAIN-1  ·  PORT 8765</Text>
        <Text font="{FONT_MONO}" size={{8.5}} color="#C8C1B4" letterSpacing={{0.8}}>STAMPED &amp; ARCHIVED</Text>
        <Text font="{FONT_MONO}" size={{8.5}} weight="bold" color="{CORAL}" letterSpacing={{0.8}}>SEQ 00419 / V</Text>
      </Frame>
    </Frame>

    <!-- Serrated torn edge right side of main ticket -->
    {serrated_edge_right("S2TearRight", 649, 10, 610, tooth=12, depth=5, fill=PAPER)}

    <!-- GIANT ROTATED CORAL-TOMATO RUBBER STAMP (transparent ink slammed across corner!) -->
    <!-- Positioned so top timestamp (00:41:09 IST) & STATUS column remain crisp and legible -->
    <Frame name="StampFrame" position="absolute" x={{432}} y={{27}} w={{180}} h={{180}} rotate={{-14}}>
      <Frame name="StampSvgSlot" position="absolute" x={{0}} y={{0}} w={{180}} h={{180}} />
      <Frame name="StampCenterBand" position="absolute" x={{46}} y={{73}} w={{88}} h={{34}} bg="{PAPER}" opacity={{0.94}} flex="col" justify="center" items="center" gap={{1}}>
        <Text name="StampLine1" font="{FONT_GROTESK}" size={{13.5}} weight="bold" color="{CORAL_INK}" letterSpacing={{1.4}} textAlign="center">SPAIN-1</Text>
        <Text name="StampLine2" font="{FONT_DISPLAY}" size={{15.5}} weight="bold" color="{CORAL_INK}" letterSpacing={{0.6}} textAlign="center" lineHeight="95%">VERIFIED</Text>
      </Frame>
    </Frame>

    <!-- Subtle torn gap guide line on drafting mat -->
    <Line name="S2GapGuide" x={{663}} y={{12}} w={{0}} h={{596}} stroke="{MAT_LINE}" strokeWidth={{1}} strokeDash="4 6" />

    <!-- Hard cobalt offset shadow behind torn voucher stub -->
    <Rectangle name="S2StubShadow" position="absolute" x={{682}} y={{34}} w={{230}} h={{566}} bg="{COBALT}" opacity={{0.24}} rotate={{2.2}} />

    <!-- TORN-AWAY VOUCHER STUB (physically shifted & tilted w/ serrated left tear edge!) -->
    <Frame name="S2VoucherWrap" position="absolute" x={{671}} y={{27}} w={{235}} h={{566}} rotate={{2.2}}>
      {serrated_edge_left("S2TearLeft", 0, 10, 556, tooth=12, depth=5, fill=STUB_PAPER)}
      <Frame name="S2VoucherStub" position="absolute" x={{5}} y={{0}} w={{230}} h={{566}} bg="{STUB_PAPER}" stroke="{CARBON}" strokeWidth={{1.5}} overflow="hidden">
      <!-- Top Coral Ribbon -->
      <Frame name="VchTop" position="absolute" x={{0}} y={{0}} w={{230}} h={{34}} bg="{CORAL_INK}" flex="row" justify="center" items="center">
        <Text font="{FONT_MONO}" size={{9}} weight="bold" color="{PAPER}" letterSpacing={{1.1}}>BEARER VOUCHER · TORN</Text>
      </Frame>

      <!-- Header -->
      <Frame name="VchHead" position="absolute" x={{0}} y={{34}} w={{230}} h={{58}} flex="col" justify="center" px={{16}} gap={{2}} stroke="{CARBON}" strokeWeights={{{{ top: 0, right: 0, bottom: 1, left: 0 }}}}>
        <Frame flex="row" justify="between" items="center" w={{198}}>
          <Text font="{FONT_GROTESK}" size={{13.5}} weight="bold" color="{CARBON}" letterSpacing={{0.3}}>STUB B · SECRET</Text>
          <Ellipse name="VchPunchedHole" w={{16}} h={{16}} bg="{MAT}" stroke="{CARBON}" strokeWidth={{1.2}} />
        </Frame>
        <Text font="{FONT_MONO}" size={{8}} color="{MUTED}" letterSpacing={{0.5}}>HOST: SPAIN-1  ·  PORT 8765</Text>
      </Frame>

      <!-- Inverted Carbon Token Reveal Block -->
      <Frame name="VchTokenBox" position="absolute" x={{16}} y={{106}} w={{198}} h={{86}} bg="{CARBON}" flex="col" justify="center" items="center" gap={{5}} px={{10}}>
        <Text font="{FONT_MONO}" size={{8}} weight="bold" color="{CORAL}" letterSpacing={{1.1}}>TOKEN · 64-HEX (MASKED)</Text>
        <Text font="{FONT_MONO}" size={{19}} weight="bold" color="{PAPER}" letterSpacing={{0.9}} fontFeatures={{{{ tnum: true }}}}>9f4c••••a81e</Text>
        <Text font="{FONT_MONO}" size={{7.5}} color="#C4BDB0" letterSpacing={{0.6}}>ONE-TIME REVEAL · STORE SAFE</Text>
      </Frame>

      <!-- 4 Crisp Letterpress Action Buttons -->
      <Frame name="VchActions" position="absolute" x={{16}} y={{210}} w={{198}} h={{208}} flex="col" gap={{10}}>
        <!-- Primary Cobalt: COPY TOKEN -->
        <Frame name="BtnCopyToken" w={{198}} h={{42}} bg="{COBALT}" stroke="{CARBON}" strokeWidth={{1.5}} flex="row" justify="between" items="center" px={{14}}>
          <Text font="{FONT_MONO}" size={{11}} weight="bold" color="{PAPER}" letterSpacing={{1.0}}>COPY TOKEN</Text>
          <Text font="{FONT_MONO}" size={{12}} weight="bold" color="{PAPER}">↗</Text>
        </Frame>
        <!-- Paper: COPY MCP -->
        <Frame name="BtnCopyMcp" w={{198}} h={{42}} bg="{PAPER}" stroke="{CARBON}" strokeWidth={{1.5}} flex="row" justify="between" items="center" px={{14}}>
          <Text font="{FONT_MONO}" size={{11}} weight="bold" color="{CARBON}" letterSpacing={{1.0}}>COPY MCP</Text>
          <Text font="{FONT_MONO}" size={{12}} color="{CARBON}">→</Text>
        </Frame>
        <!-- Paper: COPY FLEET -->
        <Frame name="BtnCopyFleet" w={{198}} h={{42}} bg="{PAPER}" stroke="{CARBON}" strokeWidth={{1.5}} flex="row" justify="between" items="center" px={{14}}>
          <Text font="{FONT_MONO}" size={{11}} weight="bold" color="{CARBON}" letterSpacing={{1.0}}>COPY FLEET</Text>
          <Text font="{FONT_MONO}" size={{12}} color="{CARBON}">→</Text>
        </Frame>
        <!-- Coral CTA with hard bottom-right border edge: OPEN /UI -->
        <Frame name="BtnOpenUiWrap" w={{198}} h={{46}}>
          <Rectangle name="OpenUiShadow" position="absolute" x={{4}} y={{4}} w={{194}} h={{42}} bg="{CARBON}" />
          <Frame name="BtnOpenUi" position="absolute" x={{0}} y={{0}} w={{194}} h={{42}} bg="{CORAL_INK}" stroke="{CARBON}" strokeWidth={{1.5}} flex="row" justify="between" items="center" px={{14}}>
            <Text font="{FONT_MONO}" size={{11.5}} weight="bold" color="{PAPER}" letterSpacing={{1.1}}>OPEN /UI</Text>
            <Vector name="OpenArrow" w={{9}} h={{11}} d="M0 0 L9 5.5 L0 11 Z" bg="{PAPER}" />
          </Frame>
        </Frame>
      </Frame>

      <!-- Mini Telemetry Spec Bar -->
      <Frame name="VchSpecs" position="absolute" x={{16}} y={{434}} w={{198}} h={{34}} flex="row" justify="between" items="center" stroke="{CARBON}" strokeWeights={{{{ top: 1, right: 0, bottom: 1, left: 0 }}}}>
        <Text font="{FONT_MONO}" size={{8}} weight="bold" color="{CORAL_INK}">RTT 14ms</Text>
        <Text font="{FONT_MONO}" size={{8}} color="{CARBON}">TLS ON</Text>
        <Text font="{FONT_MONO}" size={{8}} color="{COBALT}">ACL 0600</Text>
      </Frame>

      <!-- Bottom Voucher Barcode -->
      <Frame name="VchBarcode" position="absolute" x={{16}} y={{480}} w={{198}} h={{46}} flex="col" items="center" gap={{4}}>
        <Frame name="VchBars" w={{174}} h={{26}}>
          {barcode_rects(0, 0, 26, BAR_VOUCH, color=CARBON)}
        </Frame>
        <Text font="{FONT_MONO}" size={{8}} weight="bold" color="{CARBON}" letterSpacing={{1.4}} fontFeatures={{{{ tnum: true }}}}>VOUCH-9F4C-A81E</Text>
      </Frame>

      <!-- Bottom Cobalt Strip -->
      <Frame name="VchBot" position="absolute" x={{0}} y={{538}} w={{230}} h={{28}} bg="{COBALT}" flex="row" justify="center" items="center">
        <Text font="{FONT_MONO}" size={{8}} weight="bold" color="{PAPER}" letterSpacing={{1.0}}>KEEP PRIVATE · NO SHARE</Text>
      </Frame>
      </Frame>
    </Frame>
  </Frame>

  <!-- Bottom Drafting Sheet Colophon -->
  <Frame name="SheetColophon" position="absolute" x={{28}} y={{673}} w={{1864}} h={{18}} flex="row" justify="between" items="center">
    <Text font="{FONT_MONO}" size={{9}} color="{MUTED}" letterSpacing={{0.9}}>ANTICO TRANSIT AUTHORITY  ·  240GSM UNCOATED NEWSPRINT #F6F1E7  ·  NO. 00419</Text>
    <Frame flex="row" items="center" gap={{14}}>
      <Frame flex="row" items="center" gap={{5}}>
        <Rectangle w={{8}} h={{8}} bg="{COBALT}" />
        <Text font="{FONT_MONO}" size={{9}} color="{MUTED}" letterSpacing={{0.6}}>INK 1: #1638A6</Text>
      </Frame>
      <Frame flex="row" items="center" gap={{5}}>
        <Rectangle w={{8}} h={{8}} bg="{CORAL}" />
        <Text font="{FONT_MONO}" size={{9}} color="{MUTED}" letterSpacing={{0.6}}>INK 2: #E8432E</Text>
      </Frame>
      <Frame flex="row" items="center" gap={{5}}>
        <Rectangle w={{8}} h={{8}} bg="{CARBON}" />
        <Text font="{FONT_MONO}" size={{9}} color="{MUTED}" letterSpacing={{0.6}}>KEY: #111111</Text>
      </Frame>
      <Text font="{FONT_MONO}" size={{9}} weight="bold" color="{CARBON}" letterSpacing={{0.8}}>SHEET 02 / 02</Text>
    </Frame>
  </Frame>
</Frame>
"""

OUT_JSX.write_text(re.sub(r"<!--(.*?)-->", r"", jsx, flags=re.S), encoding="utf-8")
print(f"Wrote {OUT_JSX} ({len(jsx):,} bytes)")
