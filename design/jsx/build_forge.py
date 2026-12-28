#!/usr/bin/env python3
"""Generate Concept D — FORGE (Isometric Mecha Server-Tower Builder) JSX for OpenPencil."""

import json
import re
from pathlib import Path

DESIGN_DIR = Path("/Users/kohza/Documents/Antimatter/antico/design")
SVG_PATH = DESIGN_DIR / "art" / "isometric_core.svg"
OUT_JSX = DESIGN_DIR / "jsx" / "concept_d_forge.jsx"
OUT_ARGS = DESIGN_DIR / "jsx" / "render_args.json"

# Palette — volcanic basalt + molten gold + forge teal + warm chalk (zero AI slop)
C_MAT = "#110E0C"
C_BG = "#181412"
C_BAR = "#1E1916"
C_BAY = "#221D19"
C_WELL = "#14110F"
C_WELL_LIT = "#101614"
C_BEVEL = "#382F2A"
C_RIM = "#4F433C"
C_GOLD = "#F2B84B"
C_GOLD_DARK = "#9E711E"
C_GOLD_TINT = "#2D2414"
C_GOLD_CARD = "#292117"
C_TEAL = "#34BFA3"
C_TEAL_DARK = "#1A7562"
C_TEAL_TINT = "#122622"
C_TEAL_CARD = "#15201D"
C_TEAL_BORDER = "#2B5C51"
C_CHALK = "#F2ECE1"
C_SAND = "#C7B9AE"
C_MUTED = "#9E9086"
C_TRACK = "#2A231F"
C_EMBER = "#D9623B"


def read_svg_inner(svg_w: int, svg_h: int, standby: bool = False) -> str:
    raw = SVG_PATH.read_text(encoding="utf-8").strip()
    raw = raw.replace(' xmlns="http://www.w3.org/2000/svg"', "", 1)
    raw = raw.replace('width="320" height="300"', f'width="{svg_w}" height="{svg_h}"', 1)
    lines = []
    for ln in raw.splitlines():
        s = ln.strip()
        if s.startswith("<?xml"):
            continue
        # Remove inner corner polyline ticks baked into source SVG so viewport brackets stay single & crisp
        if s.startswith('<polyline points="') and 'stroke="#4F433C"' in s:
            continue
        lines.append(ln)
    out = "\n".join(lines)
    if standby:
        # Cold unlit standby palette — makes flipping to Screen 02 an unmistakable power-up payoff
        remap = [
            ("#A4F6E5", "#586361"),
            ("#6AE4CB", "#46504E"),
            ("#34BFA3", "#363E3C"),
            ("#1D7F6B", "#232928"),
            ("#1A5F51", "#1B201F"),
            ("#124A3F", "#161A19"),
            ("#FFD982", "#7E6B49"),
            ("#F2B84B", "#63543A"),
            ("#B87E1E", "#413726"),
        ]
        for src, dst in remap:
            out = out.replace(src, dst)
    return out


def win_controls(color: str) -> str:
    return (
        '<Frame name="WindowControls" flex="row" gap={4} items="center">'
        f'<Frame name="WinMin" w={{24}} h={{24}} bg="#181412" stroke="{C_BEVEL}" strokeWidth={{1}} rounded={{1}} justify="center" items="center">'
        f'<Vector name="MinGlyph" w={{8}} h={{2}} d="M0 1 L8 1" stroke="{color}" strokeWidth={{1.2}} />'
        '</Frame>'
        f'<Frame name="WinMax" w={{24}} h={{24}} bg="#181412" stroke="{C_BEVEL}" strokeWidth={{1}} rounded={{1}} justify="center" items="center">'
        f'<Vector name="MaxGlyph" w={{8}} h={{8}} d="M0.5 0.5 L7.5 0.5 L7.5 7.5 L0.5 7.5 Z" stroke="{color}" strokeWidth={{1.2}} />'
        '</Frame>'
        '<Frame name="WinClose" w={24} h={24} bg="#261B18" stroke="#59352B" strokeWidth={1} rounded={1} justify="center" items="center">'
        f'<Vector name="CloseGlyph" w={{8}} h={{8}} d="M1 1 L7 7 M7 1 L1 7" stroke="{C_EMBER}" strokeWidth={{1.3}} />'
        '</Frame>'
        '</Frame>'
    )


def step_pips(active_count: int, accent: str) -> str:
    labels = [("01", "LOADOUT"), ("02", "DEPLOY"), ("03", "IGNITE")]
    parts = []
    for i, (num, label) in enumerate(labels):
        lit = i < active_count
        fg = accent if lit else C_MUTED
        box_bg = accent if lit else "transparent"
        box_bd = accent if lit else C_RIM
        parts.append(
            f'<Frame name="Step{num}" flex="row" gap={{5}} items="center">'
            f'<Rectangle name="Pip{num}" w={{7}} h={{7}} bg="{box_bg}" stroke="{box_bd}" strokeWidth={{1}} />'
            f'<Text size={{9}} font="Space Mono" weight="bold" letterSpacing={{0.5}} color="{fg}">{num} {label}</Text>'
            f'</Frame>'
        )
    return "\n".join(parts)


def corner_ticks(w: int, h: int, color: str, double: bool = False) -> str:
    ln = 14
    off = 6
    out = [
        f'<Vector name="TickTL" x={{{off}}} y={{{off}}} w={{{ln}}} h={{{ln}}} d="M0 {ln} L0 0 L{ln} 0" stroke="{color}" strokeWidth={{1.5}} />',
        f'<Vector name="TickTR" x={{{w - off - ln}}} y={{{off}}} w={{{ln}}} h={{{ln}}} d="M0 0 L{ln} 0 L{ln} {ln}" stroke="{color}" strokeWidth={{1.5}} />',
        f'<Vector name="TickBL" x={{{off}}} y={{{h - off - ln}}} w={{{ln}}} h={{{ln}}} d="M0 0 L0 {ln} L{ln} {ln}" stroke="{color}" strokeWidth={{1.5}} />',
        f'<Vector name="TickBR" x={{{w - off - ln}}} y={{{h - off - ln}}} w={{{ln}}} h={{{ln}}} d="M0 {ln} L{ln} {ln} L{ln} 0" stroke="{color}" strokeWidth={{1.5}} />',
    ]
    if double:
        o2, l2 = 10, 6
        out += [
            f'<Vector name="TickTL2" x={{{o2}}} y={{{o2}}} w={{{l2}}} h={{{l2}}} d="M0 {l2} L0 0 L{l2} 0" stroke="{color}" strokeWidth={{1}} opacity={{0.55}} />',
            f'<Vector name="TickTR2" x={{{w - o2 - l2}}} y={{{o2}}} w={{{l2}}} h={{{l2}}} d="M0 0 L{l2} 0 L{l2} {l2}" stroke="{color}" strokeWidth={{1}} opacity={{0.55}} />',
            f'<Vector name="TickBL2" x={{{o2}}} y={{{h - o2 - l2}}} w={{{l2}}} h={{{l2}}} d="M0 0 L0 {l2} L{l2} {l2}" stroke="{color}" strokeWidth={{1}} opacity={{0.55}} />',
            f'<Vector name="TickBR2" x={{{w - o2 - l2}}} y={{{h - o2 - l2}}} w={{{l2}}} h={{{l2}}} d="M0 {l2} L{l2} {l2} L{l2} 0" stroke="{color}" strokeWidth={{1}} opacity={{0.55}} />',
        ]
    return "\n".join(out)


def blueprint_grid(w: int, h: int, color: str) -> str:
    lines = []
    for y in range(44, h - 20, 44):
        lines.append(f'<Rectangle name="GridH{y}" x={{12}} y={{{y}}} w={{{w - 24}}} h={{1}} bg="{color}" opacity={{0.6}} />')
    for x in range(52, w - 20, 52):
        lines.append(f'<Rectangle name="GridV{x}" x={{{x}}} y={{12}} w={{1}} h={{{h - 24}}} bg="{color}" opacity={{0.6}} />')
    return "\n".join(lines)


def layer_rail_markers(online: bool) -> str:
    accent = C_TEAL if online else C_GOLD
    specs = [("5", 66), ("4", 104), ("3", 142), ("2", 180), ("1", 218)]
    out = []
    for num, y in specs:
        pip_col = C_TEAL if online else (C_GOLD if num == "1" else C_RIM)
        txt_col = C_TEAL if online else C_MUTED
        line_col = accent if online else C_RIM
        op = "0.65" if online else "0.45"
        out.append(
            f'<Frame name="Rail{num}" x={{12}} y={{{y}}} w={{38}} h={{14}} flex="row" gap={{4}} items="center">'
            f'<Rectangle w={{4}} h={{4}} bg="{pip_col}" />'
            f'<Text size={{9}} font="Space Mono" weight="bold" color="{txt_col}">L{num}</Text>'
            f'<Rectangle w={{10}} h={{1}} bg="{line_col}" opacity={{{op}}} />'
            f'</Frame>'
        )
        out.append(
            f'<Frame name="RailR{num}" x={{374}} y={{{y + 5}}} w={{20}} h={{4}} flex="row" gap={{3}} items="center" justify="end">'
            f'<Rectangle w={{10}} h={{1}} bg="{line_col}" opacity={{{op}}} />'
            f'<Rectangle w={{4}} h={{4}} bg="{pip_col}" />'
            f'</Frame>'
        )
    return "\n".join(out)


def stack_rows(online: bool) -> str:
    rows = [
        ("1", "CHASSIS", "antico.exe + win svc", "ONLINE" if online else "QUEUED"),
        ("2", "KEY CORE", "256-bit CSPRNG token", "ONLINE" if online else "QUEUED"),
        ("3", "ACL SHIELD", "tailnet identity gate", "ONLINE" if online else "QUEUED"),
        ("4", "WG ANTENNA", "spain-1.ts.net bind", "ONLINE" if online else "QUEUED"),
        ("5", "IGNITION", "/healthz probe arm", "ONLINE" if online else "OFFLINE"),
    ]
    out = []
    for num, title, desc, state in rows:
        bar_col = C_TEAL if online else (C_GOLD if num == "1" else C_RIM)
        row_bg = "#16211E" if online else "#181412"
        row_bd = C_TEAL_BORDER if online else C_BEVEL
        state_col = C_TEAL if online else (C_GOLD if num == "1" else C_MUTED)
        badge_bg = C_TEAL_TINT if online else ("#261F14" if num == "1" else "#1D1916")
        title_col = C_CHALK if (online or num == "1") else C_SAND
        num_col = bar_col if online else C_GOLD
        out.append(
            f'<Frame name="StackLayer{num}" w="fill" h={{29}} bg="{row_bg}" stroke="{row_bd}" strokeWidth={{1}} rounded={{2}} flex="row" items="center" justify="between" pr={{8}} overflow="hidden">'
            f'<Frame name="SL{num}Left" flex="row" gap={{8}} items="center" h="fill">'
            f'<Rectangle name="SL{num}Bar" w={{3}} h={{29}} bg="{bar_col}" />'
            f'<Text size={{10}} font="Space Mono" weight="bold" color="{num_col}">[{num}]</Text>'
            f'<Text size={{10}} font="Space Grotesk" weight="bold" letterSpacing={{0.5}} color="{title_col}">{title}</Text>'
            f'<Text size={{9}} font="IBM Plex Mono" color="{C_MUTED}">{desc}</Text>'
            f'</Frame>'
            f'<Frame name="SL{num}Badge" px={{6}} py={{2}} bg="{badge_bg}" rounded={{1}} flex="row" gap={{4}} items="center">'
            f'<Rectangle w={{4}} h={{4}} bg="{state_col}" />'
            f'<Text size={{8.5}} font="Space Mono" weight="bold" letterSpacing={{0.4}} color="{state_col}">{state}</Text>'
            f'</Frame>'
            f'</Frame>'
        )
    return "\n".join(out)


def segmented_bar(filled: int, total: int, color: str, h: int = 12, gap: int = 2) -> str:
    cells = [
        f'<Rectangle name="Seg{i}" grow={{1}} h={{{h}}} bg="{color if i < filled else C_TRACK}" />'
        for i in range(total)
    ]
    return f'<Frame name="SegBar" w="fill" h={{{h}}} flex="row" gap={{{gap}}} items="center">' + "".join(cells) + "</Frame>"


def stat_row(label: str, filled: int, total: int, value: str, color: str) -> str:
    key = label.replace(" ", "")
    return (
        f'<Frame name="Stat_{key}" w="fill" h={{22}} flex="row" gap={{10}} items="center">'
        f'<Text w={{98}} size={{10}} font="Space Mono" weight="bold" letterSpacing={{0.4}} color="{C_SAND}">{label}</Text>'
        f'<Frame name="TrackWrap_{key}" grow={{1}} h={{16}} bg="{C_WELL}" stroke="{C_BEVEL}" strokeWidth={{1}} px={{2}} justify="center">'
        f'{segmented_bar(filled, total, color, h=10, gap=2)}'
        f'</Frame>'
        f'<Text w={{50}} size={{11}} font="Space Mono" weight="bold" color="{color}" textAlign="right">{value}</Text>'
        f'</Frame>'
    )


def class_card(name: str, sub: str, tag: str, icon_d: str, active: bool) -> str:
    bg = C_GOLD_CARD if active else C_BAY
    bd = C_GOLD if active else C_BEVEL
    bw = 2 if active else 1
    icon_col = C_GOLD if active else C_SAND
    icon_bd = C_GOLD if active else C_RIM
    top_col = C_GOLD if active else C_RIM
    top_h = 3 if active else 2
    badge = (
        f'<Frame name="{name}Eq" px={{5}} py={{2}} bg="{C_GOLD}" rounded={{1}}>'
        f'<Text size={{7.5}} font="Space Mono" weight="bold" letterSpacing={{0.4}} color="{C_BG}">ACTIVE</Text>'
        f'</Frame>'
        if active
        else f'<Text size={{8}} font="IBM Plex Mono" color="{C_MUTED}">OPT</Text>'
    )
    tag_col = C_GOLD if active else C_MUTED
    title_col = C_CHALK if active else C_SAND
    sub_col = C_SAND if active else C_MUTED
    pip_bg = C_GOLD if active else "transparent"
    pip_bd = C_GOLD if active else C_RIM
    title_size = 12.5 if name == "COMMANDER" else 15
    return (
        f'<Frame name="Class_{name}" grow={{1}} h={{136}} bg="{bg}" stroke="{bd}" strokeWidth={{{bw}}} rounded={{2}} overflow="hidden" flex="col">'
        f'<Rectangle name="{name}TopBar" w="fill" h={{{top_h}}} bg="{top_col}" />'
        f'<Frame name="{name}Body" w="fill" grow={{1}} pt={{10}} px={{10}} pb={{9}} flex="col" justify="between">'
        f'<Frame name="{name}Top" w="fill" flex="row" justify="between" items="start">'
        f'<Frame name="{name}IconBox" w={{30}} h={{30}} bg="{C_WELL}" stroke="{icon_bd}" strokeWidth={{1}} rounded={{2}} justify="center" items="center">'
        f'<Vector name="{name}Icon" w={{16}} h={{16}} d="{icon_d}" stroke="{icon_col}" strokeWidth={{1.6}} />'
        f'</Frame>'
        f'{badge}'
        f'</Frame>'
        f'<Frame name="{name}Labels" w="fill" flex="col" gap={{2}}>'
        f'<Text size={{{title_size}}} font="Space Grotesk" weight="bold" letterSpacing={{0.2}} color="{title_col}">{name}</Text>'
        f'<Text w="fill" size={{9.5}} font="IBM Plex Mono" color="{sub_col}">{sub}</Text>'
        f'</Frame>'
        f'<Frame name="{name}Foot" w="fill" pt={{5}} strokeWeights={{{{ top: 1, right: 0, bottom: 0, left: 0 }}}} stroke="{C_BEVEL}" flex="row" justify="between" items="center">'
        f'<Text size={{8.5}} font="Space Mono" weight="bold" letterSpacing={{0.3}} color="{tag_col}">{tag}</Text>'
        f'<Rectangle w={{5}} h={{5}} bg="{pip_bg}" stroke="{pip_bd}" strokeWidth={{1}} />'
        f'</Frame>'
        f'</Frame>'
        f'</Frame>'
    )


def loot_slot(name: str, sub: str, status: str, icon_d: str, accent: str) -> str:
    tint = C_GOLD_TINT if accent == C_GOLD else C_TEAL_TINT
    key = name.replace(" ", "").replace("/", "").replace(".", "")
    return (
        f'<Frame name="Loot_{key}" grow={{1}} h={{96}} bg="{C_WELL}" stroke="{C_BEVEL}" strokeWidth={{1}} rounded={{2}} overflow="hidden" flex="col">'
        f'<Rectangle name="RarityBar_{key}" w="fill" h={{3}} bg="{accent}" />'
        f'<Frame name="SlotInner_{key}" w="fill" grow={{1}} px={{8}} pt={{7}} pb={{7}} flex="col" justify="between" items="center">'
        f'<Frame name="ItemIconBox_{key}" w={{32}} h={{32}} bg="{tint}" stroke="{accent}" strokeWidth={{1}} rounded={{2}} justify="center" items="center">'
        f'<Vector name="ItemGlyph_{key}" w={{16}} h={{16}} d="{icon_d}" stroke="{accent}" strokeWidth={{1.6}} />'
        f'</Frame>'
        f'<Frame name="ItemText_{key}" w="fill" flex="col" gap={{1}} items="center">'
        f'<Text size={{9.5}} font="Space Mono" weight="bold" letterSpacing={{0.3}} color="{C_CHALK}">{name}</Text>'
        f'<Text size={{8}} font="IBM Plex Mono" color="{C_MUTED}">{sub}</Text>'
        f'</Frame>'
        f'<Frame name="ItemTag_{key}" px={{5}} py={{2}} bg="{tint}" rounded={{1}}>'
        f'<Text size={{7.5}} font="Space Mono" weight="bold" letterSpacing={{0.3}} color="{accent}">{status}</Text>'
        f'</Frame>'
        f'</Frame>'
        f'</Frame>'
    )


def build_jsx() -> str:
    svg_standby = read_svg_inner(272, 255, standby=True)
    svg_online = read_svg_inner(272, 255, standby=False)

    icon_scout = "M8 1.5 L14 4 L14 8.5 C14 11.8 11.2 13.8 8 14.8 C4.8 13.8 2 11.8 2 8.5 L2 4 Z M8 5.5 L8 10.5 M5.5 8 L10.5 8"
    icon_cmdr = "M2 11 L8 3 L14 11 M4.5 13 L8 8.5 L11.5 13"
    icon_ghost = "M8 2 L14 8 L8 14 L2 8 Z M8 6 L10 8 L8 10 L6 8 Z"

    icon_key = "M6 8 A3.5 3.5 0 1 1 6 7.99 M9.5 8 L15 8 L15 11 M12.5 8 L12.5 10.5"
    icon_json = "M5.5 3 L3.5 3 L3.5 6.8 L2 8 L3.5 9.2 L3.5 13 L5.5 13 M10.5 3 L12.5 3 L12.5 6.8 L14 8 L12.5 9.2 L12.5 13 L10.5 13"
    icon_fleet = "M3 4 A1.5 1.5 0 1 1 3 3.99 M13 4 A1.5 1.5 0 1 1 13 3.99 M8 12 A1.5 1.5 0 1 1 8 11.99 M4.4 4.4 L11.6 4.4 M3.8 5.3 L7.2 10.7 M12.2 5.3 L8.8 10.7"
    icon_ui = "M2 3 L14 3 L14 13 L2 13 Z M2 6 L14 6 M5 9.2 L7 10.7 L5 12 M8.5 11.5 L11.5 11.5"

    jsx = f"""<Frame name="ConceptD_FORGE_Showcase" w={{1920}} h={{700}} bg="{C_MAT}" flex="col" px={{24}} pt={{14}} pb={{12}} gap={{8}} overflow="hidden">
  <Frame name="ShowcaseHeader" w="fill" h={{26}} flex="row" justify="between" items="center" pb={{4}} strokeWeights={{{{ top: 0, right: 0, bottom: 1, left: 0 }}}} stroke="{C_BEVEL}">
    <Frame name="HeaderLeft" flex="row" gap={{10}} items="center">
      <Rectangle w={{8}} h={{8}} bg="{C_GOLD}" />
      <Text size={{13}} font="Geist Pixel" color="{C_GOLD}" letterSpacing={{0.6}}>CONCEPT D // FORGE</Text>
      <Text size={{10}} font="Space Mono" color="{C_MUTED}">—</Text>
      <Text size={{10}} font="IBM Plex Mono" color="{C_SAND}">ISOMETRIC MECHA SERVER-TOWER BUILDER</Text>
    </Frame>
    <Frame name="HeaderRight" flex="row" gap={{14}} items="center">
      <Text size={{10}} font="Space Mono" color="{C_MUTED}">antico-setup.exe</Text>
      <Text size={{10}} font="IBM Plex Mono" color="{C_MUTED}">01 LOADOUT &amp; CLASS  ·  02 SECTOR CLEARED</Text>
    </Frame>
  </Frame>

  <Frame name="PairedFrames" w="fill" h={{620}} flex="row" gap={{32}} justify="center" items="center">

    <Frame name="Screen01_Loadout" w={{920}} h={{620}} bg="{C_BG}" stroke="{C_RIM}" strokeWidth={{1}} rounded={{3}} overflow="hidden" flex="col">
      <Frame name="S1_Titlebar" w={{920}} h={{36}} bg="{C_BAR}" strokeWeights={{{{ top: 0, right: 0, bottom: 1, left: 0 }}}} stroke="{C_BEVEL}" px={{14}} flex="row" justify="between" items="center">
        <Frame name="S1_TitleLeft" flex="row" gap={{9}} items="center">
          <Frame name="S1_Mark" w={{12}} h={{12}} bg="{C_GOLD}" justify="center" items="center">
            <Rectangle w={{4}} h={{4}} bg="{C_BG}" />
          </Frame>
          <Text size={{13}} font="Geist Pixel" color="{C_CHALK}" letterSpacing={{0.5}}>FORGE</Text>
          <Text size={{11}} font="Space Mono" color="{C_MUTED}">//</Text>
          <Text size={{11}} font="Space Mono" weight="bold" color="{C_GOLD}">SPAIN-1</Text>
          <Rectangle w={{1}} h={{14}} bg="{C_BEVEL}" />
          <Text size={{10}} font="IBM Plex Mono" color="{C_SAND}">01 // LOADOUT &amp; CLASS</Text>
        </Frame>
        <Frame name="S1_TitleRight" flex="row" gap={{16}} items="center">
          <Frame name="S1_Steps" flex="row" gap={{12}} items="center">
            {step_pips(1, C_GOLD)}
          </Frame>
          {win_controls(C_SAND)}
        </Frame>
      </Frame>

      <Frame name="S1_Body" w={{920}} h={{584}} p={{16}} flex="row" gap={{16}}>
        <Frame name="S1_LeftBay" w={{432}} h={{552}} bg="{C_BAY}" stroke="{C_BEVEL}" strokeWidth={{1}} rounded={{2}} p={{12}} flex="col" gap={{8}}>
          <Frame name="S1_BayHeader" w="fill" h={{22}} flex="row" justify="between" items="center">
            <Text size={{10}} font="Space Mono" weight="bold" letterSpacing={{0.6}} color="{C_SAND}">BAY-01 // ASSEMBLY VIEWPORT</Text>
            <Frame name="S1_NodeBadge" px={{7}} py={{3}} bg="{C_GOLD_TINT}" stroke="{C_GOLD}" strokeWidth={{1}} rounded={{1}} flex="row" gap={{5}} items="center">
              <Rectangle w={{4}} h={{4}} bg="{C_GOLD}" />
              <Text size={{9.5}} font="Space Mono" weight="bold" letterSpacing={{0.5}} color="{C_GOLD}">SPAIN-1 // LVL 01</Text>
            </Frame>
          </Frame>

          <Frame name="S1_Viewport" w={{406}} h={{302}} bg="{C_WELL}" stroke="{C_BEVEL}" strokeWidth={{1}} rounded={{1}} overflow="hidden">
            {blueprint_grid(406, 302, "#241E1B")}
            <Frame name="S1_IsoWrap" x={{67}} y={{24}} w={{272}} h={{255}}>
              {svg_standby}
            </Frame>
            {corner_ticks(406, 302, C_GOLD, double=False)}
            {layer_rail_markers(online=False)}
            <Text x={{18}} y={{13}} size={{8.5}} font="IBM Plex Mono" color="{C_MUTED}">ELEV 30°  AZ 45°</Text>
            <Frame name="S1_RigState" x={{290}} y={{11}} px={{5}} py={{2}} bg="#261A14" stroke="{C_EMBER}" strokeWidth={{1}} flex="row" gap={{4}} items="center">
              <Rectangle w={{4}} h={{4}} bg="{C_EMBER}" />
              <Text size={{8}} font="Space Mono" weight="bold" color="{C_EMBER}">RIG: STANDBY</Text>
            </Frame>
            <Text x={{18}} y={{279}} size={{8.5}} font="Space Mono" color="{C_MUTED}">STACK: 0/5 ARMED</Text>
            <Text x={{296}} y={{279}} size={{8.5}} font="IBM Plex Mono" color="{C_MUTED}">PRE-FLIGHT SIM</Text>
          </Frame>

          <Frame name="S1_StackHeader" w="fill" h={{16}} flex="row" justify="between" items="center" pt={{2}}>
            <Text size={{9.5}} font="Space Mono" weight="bold" letterSpacing={{0.6}} color="{C_SAND}">TOWER STACK SLOTS</Text>
            <Text size={{9}} font="Space Mono" weight="bold" color="{C_GOLD}">[0/5] ARMED</Text>
          </Frame>

          <Frame name="S1_StackList" w="fill" flex="col" gap={{5}}>
            {stack_rows(online=False)}
          </Frame>
        </Frame>

        <Frame name="S1_RightBay" w={{440}} h={{552}} flex="col" gap={{10}}>
          <Frame name="S1_ClassSection" w="fill" flex="col" gap={{6}}>
            <Frame name="S1_ClassHeader" w="fill" h={{16}} flex="row" justify="between" items="center">
              <Text size={{10}} font="Space Mono" weight="bold" letterSpacing={{0.6}} color="{C_SAND}">CHASSIS CLASS</Text>
              <Text size={{9}} font="IBM Plex Mono" color="{C_MUTED}">CHOOSE RIG PROFILE</Text>
            </Frame>
            <Frame name="S1_ClassRow" w="fill" h={{136}} flex="row" gap={{8}}>
              {class_card("SCOUT", "Scoped C:\\work", "SAFE DEFAULT", icon_scout, active=True)}
              {class_card("COMMANDER", "Arbitrary paths", "FULL ACCESS", icon_cmdr, active=False)}
              {class_card("GHOST", "Tagged peer only", "READ / RELAY", icon_ghost, active=False)}
            </Frame>
          </Frame>

          <Frame name="S1_StatsBay" w="fill" bg="{C_BAY}" stroke="{C_BEVEL}" strokeWidth={{1}} rounded={{2}} p={{12}} flex="col" gap={{9}}>
            <Frame name="S1_StatsHeader" w="fill" flex="row" justify="between" items="center" pb={{2}} strokeWeights={{{{ top: 0, right: 0, bottom: 1, left: 0 }}}} stroke="{C_BEVEL}">
              <Text size={{10}} font="Space Mono" weight="bold" letterSpacing={{0.6}} color="{C_SAND}">UNIT STATS</Text>
              <Text size={{9.5}} font="Space Mono" weight="bold" color="{C_GOLD}">PROFILE: SCOUT</Text>
            </Frame>
            {stat_row("CONTAINMENT", 19, 20, "96", C_TEAL)}
            {stat_row("TOOLKIT", 20, 20, "30/30", C_GOLD)}
            {stat_row("AC ARMOR", 20, 20, "100", C_TEAL)}
            {stat_row("MESH SPEED", 16, 20, "214ms", C_GOLD)}
            <Frame name="S1_StatsMeta" w="fill" pt={{3}} strokeWeights={{{{ top: 1, right: 0, bottom: 0, left: 0 }}}} stroke="{C_BEVEL}" flex="row" justify="between" items="center">
              <Text size={{8.5}} font="IBM Plex Mono" color="{C_MUTED}">SANDBOX: STRICT  ·  SHELL: PWSH</Text>
              <Text size={{8.5}} font="IBM Plex Mono" color="{C_MUTED}">CRT: STATIC  ·  NO DEPS</Text>
            </Frame>
          </Frame>

          <Frame name="S1_NodeBay" w="fill" bg="{C_BAY}" stroke="{C_BEVEL}" strokeWidth={{1}} rounded={{2}} p={{12}} flex="col" gap={{8}}>
            <Frame name="S1_NodeHeader" w="fill" flex="row" justify="between" items="center">
              <Text size={{10}} font="Space Mono" weight="bold" letterSpacing={{0.6}} color="{C_SAND}">NODE ID</Text>
              <Text size={{8.5}} font="IBM Plex Mono" color="{C_MUTED}">TAILNET HOSTNAME</Text>
            </Frame>
            <Frame name="S1_NodeInput" w="fill" h={{38}} bg="{C_WELL}" stroke="{C_RIM}" strokeWidth={{1}} rounded={{2}} px={{12}} flex="row" justify="between" items="center">
              <Frame name="S1_InputLeft" flex="row" gap={{8}} items="center">
                <Text size={{13}} font="Space Mono" weight="bold" color="{C_GOLD}">&gt;</Text>
                <Text size={{14}} font="Space Mono" weight="bold" letterSpacing={{0.8}} color="{C_CHALK}">SPAIN-1</Text>
                <Rectangle name="Cursor" w={{7}} h={{15}} bg="{C_GOLD}" />
              </Frame>
              <Text size={{11}} font="IBM Plex Mono" color="{C_MUTED}">.ts.net</Text>
            </Frame>
            <Frame name="S1_NodeMeta" w="fill" flex="row" justify="between" items="center">
              <Text size={{9}} font="IBM Plex Mono" color="{C_SAND}">OWNER: <Span color="{C_CHALK}">master@tailnet</Span></Text>
              <Text size={{9}} font="IBM Plex Mono" color="{C_SAND}">BIND: <Span color="{C_CHALK}">127.0.0.1:8765</Span></Text>
            </Frame>
          </Frame>

          <Frame name="S1_DeployFooter" w="fill" grow={{1}} flex="col" justify="end" gap={{6}}>
            <Frame name="S1_DeployBevel" w="fill" h={{54}} bg="{C_GOLD_DARK}" rounded={{2}} pb={{4}}>
              <Frame name="S1_DeployBtn" w="fill" h={{50}} bg="{C_GOLD}" rounded={{2}} px={{16}} flex="row" justify="between" items="center">
                <Frame name="S1_BtnLeft" flex="row" gap={{10}} items="center">
                  <Frame name="S1_BtnPip" w={{10}} h={{10}} bg="{C_BG}" justify="center" items="center">
                    <Rectangle w={{4}} h={{4}} bg="{C_GOLD}" />
                  </Frame>
                  <Text size={{16}} font="Space Grotesk" weight="bold" letterSpacing={{1.2}} color="{C_BG}">DEPLOY UNIT</Text>
                </Frame>
                <Frame name="S1_BtnRight" flex="row" gap={{10}} items="center">
                  <Vector name="DeployArrow" w={{14}} h={{14}} d="M2 7 L11 7 M7 3 L11 7 L7 11" stroke="{C_BG}" strokeWidth={{2.2}} />
                  <Frame name="S1_Keycap" px={{6}} py={{3}} bg="{C_BG}" rounded={{1}}>
                    <Text size={{8.5}} font="Space Mono" weight="bold" letterSpacing={{0.5}} color="{C_GOLD}">ENTER</Text>
                  </Frame>
                </Frame>
              </Frame>
            </Frame>
            <Frame name="S1_FooterMeta" w="fill" flex="row" justify="between" items="center">
              <Text size={{8.5}} font="IBM Plex Mono" color="{C_MUTED}">C:\\Program Files\\Antico\\antico.exe</Text>
              <Text size={{8.5}} font="IBM Plex Mono" color="{C_MUTED}">6.0 MB PAYLOAD  ·  ZLIB 2.4 MB</Text>
            </Frame>
          </Frame>
        </Frame>
      </Frame>
    </Frame>

    <Frame name="Screen02_Cleared" w={{920}} h={{620}} bg="{C_BG}" stroke="{C_TEAL_BORDER}" strokeWidth={{1}} rounded={{3}} overflow="hidden" flex="col">
      <Frame name="S2_Titlebar" w={{920}} h={{36}} bg="{C_BAR}" strokeWeights={{{{ top: 0, right: 0, bottom: 1, left: 0 }}}} stroke="{C_TEAL_BORDER}" px={{14}} flex="row" justify="between" items="center">
        <Frame name="S2_TitleLeft" flex="row" gap={{9}} items="center">
          <Frame name="S2_Mark" w={{12}} h={{12}} bg="{C_TEAL}" justify="center" items="center">
            <Rectangle w={{4}} h={{4}} bg="{C_BG}" />
          </Frame>
          <Text size={{13}} font="Geist Pixel" color="{C_CHALK}" letterSpacing={{0.5}}>FORGE</Text>
          <Text size={{11}} font="Space Mono" color="{C_MUTED}">//</Text>
          <Text size={{11}} font="Space Mono" weight="bold" color="{C_TEAL}">SPAIN-1</Text>
          <Rectangle w={{1}} h={{14}} bg="{C_TEAL_BORDER}" />
          <Text size={{10}} font="IBM Plex Mono" color="{C_SAND}">02 // SECTOR CLEARED</Text>
        </Frame>
        <Frame name="S2_TitleRight" flex="row" gap={{16}} items="center">
          <Frame name="S2_Steps" flex="row" gap={{12}} items="center">
            {step_pips(3, C_TEAL)}
          </Frame>
          {win_controls(C_SAND)}
        </Frame>
      </Frame>

      <Frame name="S2_Body" w={{920}} h={{584}} p={{16}} flex="row" gap={{16}}>
        <Frame name="S2_LeftBay" w={{432}} h={{552}} bg="{C_BAY}" stroke="{C_TEAL_BORDER}" strokeWidth={{1}} rounded={{2}} p={{12}} flex="col" gap={{8}}>
          <Frame name="S2_BayHeader" w="fill" h={{22}} flex="row" justify="between" items="center">
            <Text size={{10}} font="Space Mono" weight="bold" letterSpacing={{0.6}} color="{C_SAND}">BAY-01 // REACTOR ONLINE</Text>
            <Frame name="S2_OnlineBadge" px={{7}} py={{3}} bg="{C_TEAL_TINT}" stroke="{C_TEAL}" strokeWidth={{1}} rounded={{1}} flex="row" gap={{5}} items="center">
              <Rectangle w={{4}} h={{4}} bg="{C_TEAL}" />
              <Text size={{9.5}} font="Space Mono" weight="bold" letterSpacing={{0.5}} color="{C_TEAL}">[5/5] ONLINE</Text>
            </Frame>
          </Frame>

          <Frame name="S2_Viewport" w={{406}} h={{302}} bg="{C_WELL_LIT}" stroke="{C_TEAL_BORDER}" strokeWidth={{1}} rounded={{1}} overflow="hidden">
            {blueprint_grid(406, 302, "#1A2B26")}
            <Frame name="S2_IsoWrap" x={{67}} y={{24}} w={{272}} h={{255}}>
              {svg_online}
            </Frame>
            {corner_ticks(406, 302, C_TEAL, double=True)}
            {layer_rail_markers(online=True)}
            <Text x={{18}} y={{13}} size={{8.5}} font="Space Mono" weight="bold" color="{C_TEAL}">PWR: 100% NOMINAL</Text>
            <Frame name="S2_RigState" x={{286}} y={{11}} px={{5}} py={{2}} bg="{C_TEAL_TINT}" stroke="{C_TEAL}" strokeWidth={{1}} flex="row" gap={{4}} items="center">
              <Rectangle w={{4}} h={{4}} bg="{C_TEAL}" />
              <Text size={{8}} font="Space Mono" weight="bold" color="{C_TEAL}">LINK: ARMED</Text>
            </Frame>
            <Text x={{18}} y={{279}} size={{8.5}} font="Space Mono" weight="bold" color="{C_TEAL}">CORE: 5/5 ONLINE</Text>
            <Text x={{290}} y={{279}} size={{8.5}} font="IBM Plex Mono" color="{C_SAND}">SECTOR: SPAIN-1</Text>
          </Frame>

          <Frame name="S2_StackHeader" w="fill" h={{16}} flex="row" justify="between" items="center" pt={{2}}>
            <Text size={{9.5}} font="Space Mono" weight="bold" letterSpacing={{0.6}} color="{C_SAND}">TOWER STACK SLOTS</Text>
            <Text size={{9}} font="Space Mono" weight="bold" color="{C_TEAL}">[5/5] ONLINE</Text>
          </Frame>

          <Frame name="S2_StackList" w="fill" flex="col" gap={{5}}>
            {stack_rows(online=True)}
          </Frame>
        </Frame>

        <Frame name="S2_RightBay" w={{440}} h={{552}} flex="col" gap={{10}}>
          <Frame name="S2_Banner" w="fill" h={{104}} bg="{C_TEAL_CARD}" stroke="{C_TEAL}" strokeWidth={{1}} rounded={{2}} flex="row" overflow="hidden">
            <Rectangle name="BannerAccent" w={{5}} h={{104}} bg="{C_GOLD}" />
            <Frame name="BannerInner" grow={{1}} h="fill" px={{16}} py={{13}} flex="col" justify="between">
              <Frame name="BannerKicker" flex="row" gap={{6}} items="center">
                <Rectangle w={{5}} h={{5}} bg="{C_TEAL}" />
                <Text size={{9.5}} font="Space Mono" weight="bold" letterSpacing={{1.0}} color="{C_TEAL}">SECTOR CLEARED // IGNITED</Text>
              </Frame>
              <Text size={{23}} font="Geist Pixel" color="{C_CHALK}" letterSpacing={{0.5}} lineHeight={{27}}>UNIT SPAIN-1 DEPLOYED</Text>
              <Text size={{9.5}} font="IBM Plex Mono" color="{C_SAND}">Scout class armed  ·  C:\\work scoped  ·  Zero faults</Text>
            </Frame>
          </Frame>

          <Frame name="S2_IgnitionBay" w="fill" bg="{C_BAY}" stroke="{C_BEVEL}" strokeWidth={{1}} rounded={{2}} p={{12}} flex="col" gap={{8}}>
            <Frame name="S2_IgnHeader" w="fill" flex="row" justify="between" items="center">
              <Text size={{10}} font="Space Mono" weight="bold" letterSpacing={{0.6}} color="{C_SAND}">IGNITION CHARGE</Text>
              <Text size={{16}} font="Geist Pixel" color="{C_TEAL}" letterSpacing={{0.6}}>100%</Text>
            </Frame>
            <Frame name="S2_IgnTrack" w="fill" h={{24}} bg="{C_WELL}" stroke="{C_TEAL_BORDER}" strokeWidth={{1}} p={{2}} justify="center">
              {segmented_bar(24, 24, C_TEAL, h=18, gap=2)}
            </Frame>
            <Frame name="S2_IgnScale" w="fill" flex="row" justify="between" items="center">
              <Text size={{8}} font="IBM Plex Mono" color="{C_MUTED}">0%</Text>
              <Text size={{8}} font="IBM Plex Mono" color="{C_MUTED}">CHASSIS</Text>
              <Text size={{8}} font="IBM Plex Mono" color="{C_MUTED}">KEY</Text>
              <Text size={{8}} font="IBM Plex Mono" color="{C_MUTED}">ACL</Text>
              <Text size={{8}} font="IBM Plex Mono" color="{C_MUTED}">WG MESH</Text>
              <Text size={{8}} font="Space Mono" weight="bold" color="{C_TEAL}">LOCKED</Text>
            </Frame>
          </Frame>

          <Frame name="S2_LootBay" w="fill" bg="{C_BAY}" stroke="{C_BEVEL}" strokeWidth={{1}} rounded={{2}} p={{12}} flex="col" gap={{8}}>
            <Frame name="S2_LootHeader" w="fill" flex="row" justify="between" items="center">
              <Text size={{10}} font="Space Mono" weight="bold" letterSpacing={{0.6}} color="{C_SAND}">LOOT / KEY DROPS</Text>
              <Text size={{9}} font="Space Mono" weight="bold" color="{C_GOLD}">4 ARTIFACTS ACQUIRED</Text>
            </Frame>
            <Frame name="S2_LootRow" w="fill" h={{96}} flex="row" gap={{8}}>
              {loot_slot("TOKEN.KEY", "256-BIT", "COPIED", icon_key, C_GOLD)}
              {loot_slot("MCP.JSON", "30 TOOLS", "WRITTEN", icon_json, C_TEAL)}
              {loot_slot("FLEET.CFG", "PEER #02", "SYNCED", icon_fleet, C_TEAL)}
              {loot_slot("LIVE /UI", "PORT 8765", "READY", icon_ui, C_GOLD)}
            </Frame>
          </Frame>

          <Frame name="S2_TelemetryBay" w="fill" bg="{C_WELL}" stroke="{C_BEVEL}" strokeWidth={{1}} rounded={{2}} p={{12}} flex="col" gap={{8}}>
            <Frame name="S2_TelHeader" w="fill" flex="row" justify="between" items="center">
              <Text size={{10}} font="Space Mono" weight="bold" letterSpacing={{0.6}} color="{C_SAND}">COMBAT TELEMETRY</Text>
              <Frame name="S2_LiveDot" flex="row" gap={{5}} items="center">
                <Rectangle w={{5}} h={{5}} bg="{C_TEAL}" />
                <Text size={{8.5}} font="Space Mono" weight="bold" color="{C_TEAL}">LIVE PROBE</Text>
              </Frame>
            </Frame>
            <Frame name="S2_TelHero" w="fill" h={{38}} bg="#181513" stroke="{C_TEAL_BORDER}" strokeWidth={{1}} rounded={{1}} px={{12}} flex="row" justify="between" items="center">
              <Text size={{14}} font="Space Mono" weight="bold" color="{C_TEAL}">200 OK</Text>
              <Text size={{14}} font="Space Mono" color="{C_MUTED}">·</Text>
              <Text size={{14}} font="Space Mono" weight="bold" color="{C_GOLD}">14ms</Text>
              <Text size={{14}} font="Space Mono" color="{C_MUTED}">·</Text>
              <Text size={{12.5}} font="Space Mono" weight="bold" letterSpacing={{0.4}} color="{C_CHALK}">30 TOOLS ARMED</Text>
            </Frame>
            <Frame name="S2_TelGrid" w="fill" flex="row" gap={{8}}>
              <Frame name="S2_K1" grow={{1}} bg="#1B1714" stroke="{C_BEVEL}" strokeWidth={{1}} px={{9}} py={{6}} flex="col" gap={{2}}>
                <Text size={{7.5}} font="IBM Plex Mono" color="{C_MUTED}">ENDPOINT</Text>
                <Text size={{9}} font="Space Mono" weight="bold" color="{C_CHALK}">spain-1.ts.net</Text>
              </Frame>
              <Frame name="S2_K2" w={{136}} bg="#1B1714" stroke="{C_BEVEL}" strokeWidth={{1}} px={{9}} py={{6}} flex="col" gap={{2}}>
                <Text size={{7.5}} font="IBM Plex Mono" color="{C_MUTED}">CHASSIS</Text>
                <Text size={{9}} font="Space Mono" weight="bold" color="{C_GOLD}">SCOUT // C:\\work</Text>
              </Frame>
              <Frame name="S2_K3" w={{114}} bg="#1B1714" stroke="{C_BEVEL}" strokeWidth={{1}} px={{9}} py={{6}} flex="col" gap={{2}}>
                <Text size={{7.5}} font="IBM Plex Mono" color="{C_MUTED}">DAEMON</Text>
                <Text size={{9}} font="Space Mono" weight="bold" color="{C_TEAL}">PID 4820 · UP</Text>
              </Frame>
            </Frame>
          </Frame>

          <Frame name="S2_Actions" w="fill" grow={{1}} flex="row" gap={{10}} items="end">
            <Frame name="S2_OpenBevel" grow={{1}} h={{48}} bg="{C_TEAL_DARK}" rounded={{2}} pb={{4}}>
              <Frame name="S2_OpenBtn" w="fill" h={{44}} bg="{C_TEAL}" rounded={{2}} px={{14}} flex="row" justify="between" items="center">
                <Text size={{13.5}} font="Space Grotesk" weight="bold" letterSpacing={{0.9}} color="{C_BG}">OPEN /UI CONSOLE</Text>
                <Vector name="OpenArrow" w={{13}} h={{13}} d="M2 11 L11 2 M5 2 L11 2 L11 8" stroke="{C_BG}" strokeWidth={{2}} />
              </Frame>
            </Frame>
            <Frame name="S2_CopyBevel" w={{164}} h={{48}} bg="#3D342E" rounded={{2}} pb={{4}}>
              <Frame name="S2_CopyBtn" w="fill" h={{44}} bg="#2A2420" stroke="#5A4D45" strokeWidth={{1}} rounded={{2}} justify="center" items="center">
                <Text size={{12}} font="Space Grotesk" weight="bold" letterSpacing={{0.7}} color="{C_CHALK}">COPY MCP JSON</Text>
              </Frame>
            </Frame>
          </Frame>
        </Frame>
      </Frame>
    </Frame>
  </Frame>

  <Frame name="ShowcaseFooter" w="fill" h={{16}} flex="row" justify="between" items="center">
    <Text size={{8.5}} font="IBM Plex Mono" color="{C_MUTED}">PALETTE: BASALT #181412  ·  CLAY #221D19  ·  GOLD #F2B84B  ·  TEAL #34BFA3  ·  CHALK #F2ECE1</Text>
    <Text size={{8.5}} font="IBM Plex Mono" color="{C_MUTED}">FONTS: GEIST PIXEL  ·  SPACE GROTESK  ·  SPACE MONO  ·  IBM PLEX MONO</Text>
  </Frame>
</Frame>"""
    return jsx


def main() -> None:
    jsx = build_jsx()
    # Sanity check: no bare numeric JSX props like gap=4 (except inside SVG attributes)
    non_svg = re.sub(r"<svg[\s\S]*?</svg>", "", jsx)
    bad = re.findall(r'\b(w|h|x|y|p|px|py|pt|pr|pb|pl|gap|size|grow|rounded|strokeWidth|opacity|letterSpacing|lineHeight)=\d', non_svg)
    if bad:
        raise SystemExit(f"Found unbraced JSX numeric props: {bad}")
    OUT_JSX.parent.mkdir(parents=True, exist_ok=True)
    OUT_JSX.write_text(jsx, encoding="utf-8")
    OUT_ARGS.write_text(json.dumps({"jsx": jsx, "x": 0, "y": 0}), encoding="utf-8")
    print(f"OK — wrote {OUT_JSX} ({len(jsx):,} bytes) + {OUT_ARGS}")


if __name__ == "__main__":
    main()
