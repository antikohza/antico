#!/usr/bin/env python3
"""Generate Concept E — Pure Monochrome (Light + Dark) antico installer for OpenPencil."""

import json
import re
import subprocess
from pathlib import Path

DESIGN_DIR = Path("/Users/kohza/Documents/Antimatter/antico/design")
JSX_DIR = DESIGN_DIR / "jsx"
BLANK_HTML = JSX_DIR / "blank.html"
OPENPENCIL = "/Users/kohza/.local/bin/openpencil"

OUT_JSX = JSX_DIR / "concept_e_mono.jsx"
OUT_ARGS = JSX_DIR / "concept_e_mono_args.json"
OUT_FIG = DESIGN_DIR / "concept_e_mono.fig"
OUT_PNG_ALL = DESIGN_DIR / "concept_e_mono.png"
OUT_PNG_LIGHT = DESIGN_DIR / "concept_e_mono_light.png"
OUT_PNG_DARK = DESIGN_DIR / "concept_e_mono_dark.png"

# Strict pure greyscale palettes — every hex has R == G == B (ZERO chroma anywhere)
LIGHT = {
    "name": "Light",
    "mat": "#EFEFEF",
    "win": "#FAFAFA",
    "card": "#FFFFFF",
    "chip": "#F0F0F0",
    "ink": "#0A0A0A",       # 19.8:1 on #FFFFFF, 18.9:1 on #FAFAFA
    "inv": "#FAFAFA",       # inverted text on #0A0A0A button/badge
    "muted": "#525252",     # 7.8:1 on #FFFFFF, 7.5:1 on #FAFAFA
    "subtle": "#636363",    # 5.9:1 on #FFFFFF, 5.7:1 on #FAFAFA, 5.2:1 on #EFEFEF
    "border": "#E5E5E5",
    "strong": "#CCCCCC",
    "track": "#E0E0E0",
    "ring": "#8A8A8A",
    "ring_soft": "#CFCFCF",
    "dot_halo": "#D8D8D8",
    "win_shadow": "0 20 50 #00000014, 0 4 12 #0000000A",
    "card_shadow": "0 1 2 #00000008",
    "thumb_shadow": "0 1 3 #00000024",
    "theme_icon": "lucide:moon",
}

DARK = {
    "name": "Dark",
    "mat": "#050505",
    "win": "#0A0A0A",
    "card": "#141414",
    "chip": "#1C1C1C",
    "ink": "#FAFAFA",       # 17.6:1 on #141414, 18.9:1 on #0A0A0A
    "inv": "#0A0A0A",       # inverted text on #FAFAFA button/badge
    "muted": "#A8A8A8",     # 7.5:1 on #141414, 8.2:1 on #0A0A0A
    "subtle": "#8F8F8F",    # 5.4:1 on #141414, 6.0:1 on #0A0A0A, 6.3:1 on #050505
    "border": "#2A2A2A",
    "strong": "#3D3D3D",
    "track": "#262626",
    "ring": "#6B6B6B",
    "ring_soft": "#2E2E2E",
    "dot_halo": "#2A2A2A",
    "win_shadow": "0 18 44 #00000070",
    "card_shadow": "0 1 2 #00000040",
    "thumb_shadow": "0 1 3 #00000050",
    "theme_icon": "lucide:sun",
}

WIN_W = 580
WIN_H = 500
GAP_X = 40
PAD_X = 56
BOARD_W = PAD_X * 2 + WIN_W * 3 + GAP_X * 2  # 1932
BOARD_H = 668  # 48 top + 40 header + 24 gap + 500 win + 22 gap + 18 footer + 16 bottom


def mono_mark_mini(name: str, stroke: str, h: int = 14) -> str:
    """Crisp two-ring interlocking link mark matching design/art/mono_mark.svg, zero clipping."""
    d = h - 2.0
    sep = round(d * 0.72, 1)
    sw = round(max(1.25, h * 0.10), 2)
    dot = round(max(2.0, h * 0.16), 1)
    w = int(round(sep + d + 2))
    cy = h / 2.0
    r_x1 = 1.0
    r_x2 = 1.0 + sep
    c1 = r_x1 + d / 2.0
    c2 = r_x2 + d / 2.0
    return (
        f'<Frame name="{name}" w={{{w}}} h={{{h}}}>'
        f'<Ellipse name="{name}L" x={{{r_x1:.1f}}} y={{1}} w={{{d:.1f}}} h={{{d:.1f}}} stroke="{stroke}" strokeWidth={{{sw}}} />'
        f'<Ellipse name="{name}R" x={{{r_x2:.1f}}} y={{1}} w={{{d:.1f}}} h={{{d:.1f}}} stroke="{stroke}" strokeWidth={{{sw}}} />'
        f'<Line name="{name}Bridge" x={{{c1:.1f}}} y={{{cy:.1f}}} w={{{sep:.1f}}} h={{0}} stroke="{stroke}" strokeWidth={{{round(sw * 0.85, 2)}}} strokeCap="round" />'
        f'<Ellipse name="{name}DotL" x={{{c1 - dot / 2:.1f}}} y={{{cy - dot / 2:.1f}}} w={{{dot:.1f}}} h={{{dot:.1f}}} bg="{stroke}" />'
        f'<Ellipse name="{name}DotR" x={{{c2 - dot / 2:.1f}}} y={{{cy - dot / 2:.1f}}} w={{{dot:.1f}}} h={{{dot:.1f}}} bg="{stroke}" />'
        f'</Frame>'
    )


def mono_mark_hero(t: dict) -> str:
    """Sculptural Working-screen centerpiece: two interlocking rings drawing together."""
    return (
        f'<Frame name="HeroMarkStage" w={{280}} h={{88}}>'
        f'<Line name="AxisH" x={{16}} y={{44}} w={{248}} h={{0}} stroke="{t["border"]}" strokeWidth={{1}} />'
        # Quiet concentric orbital guide rings
        f'<Ellipse name="HaloL" x={{84}} y={{6}} w={{76}} h={{76}} stroke="{t["ring_soft"]}" strokeWidth={{1}} strokeDash={{[3, 4]}} />'
        f'<Ellipse name="HaloR" x={{120}} y={{6}} w={{76}} h={{76}} stroke="{t["ring_soft"]}" strokeWidth={{1}} strokeDash={{[3, 4]}} />'
        # Crisp interlocking primary rings (left & right laptop nodes)
        f'<Ellipse name="NodeRingL" x={{96}} y={{18}} w={{52}} h={{52}} stroke="{t["ink"]}" strokeWidth={{2.25}} />'
        f'<Ellipse name="NodeRingR" x={{132}} y={{18}} w={{52}} h={{52}} stroke="{t["ink"]}" strokeWidth={{2.25}} />'
        # Precision bridge line + anchor dots + subtle midpoint tick
        f'<Line name="BridgeSpan" x={{122}} y={{44}} w={{36}} h={{0}} stroke="{t["ink"]}" strokeWidth={{1.75}} strokeCap="round" />'
        f'<Ellipse name="NodeDotL" x={{118}} y={{40}} w={{8}} h={{8}} bg="{t["ink"]}" />'
        f'<Ellipse name="NodeDotR" x={{154}} y={{40}} w={{8}} h={{8}} bg="{t["ink"]}" />'
        f'<Ellipse name="BridgePulse" x={{136}} y={{40}} w={{8}} h={{8}} bg="{t["win"]}" stroke="{t["ink"]}" strokeWidth={{1.75}} />'
        f'</Frame>'
    )


def window_chrome(t: dict, step: int) -> str:
    """Quiet shared window chrome: wordmark + 3-bar step rail + theme toggle + mono min/close."""
    bars = []
    for i in range(1, 4):
        if i == step:
            bars.append(f'<Rectangle name="RailBar{i}" w={{18}} h={{3}} rounded={{2}} bg="{t["ink"]}" />')
        elif i < step:
            bars.append(f'<Rectangle name="RailBar{i}" w={{8}} h={{3}} rounded={{2}} bg="{t["muted"]}" />')
        else:
            bars.append(f'<Rectangle name="RailBar{i}" w={{8}} h={{3}} rounded={{2}} bg="{t["track"]}" />')

    return (
        f'<Frame name="Chrome" w="fill" h={{48}} px={{20}} flex="row" justify="between" items="center" strokeWeights={{{{ bottom: 1 }}}} stroke="{t["border"]}">'
        f'  <Frame name="ChromeLeft" flex="row" gap={{10}} items="center">'
        f'    {mono_mark_mini(f"BrandMark{t["name"]}{step}", t["ink"], 14)}'
        f'    <Text name="Wordmark" font="Geist" weight="semibold" size={{14}} letterSpacing={{-0.3}} color="{t["ink"]}">antico</Text>'
        f'    <Rectangle name="ChromeSep" w={{1}} h={{12}} bg="{t["border"]}" />'
        f'    <Frame name="StepRail" flex="row" gap={{5}} items="center">{"".join(bars)}</Frame>'
        f'    <Text name="StepCount" font="Geist Mono" weight="normal" size={{12}} letterSpacing={{0.2}} fontFeatures={{{{ tnum: true }}}} color="{t["subtle"]}">{step} / 3</Text>'
        f'  </Frame>'
        f'  <Frame name="ChromeRight" flex="row" gap={{6}} items="center">'
        f'    <Frame name="ThemeToggle" w={{28}} h={{28}} rounded={{7}} bg="{t["card"]}" stroke="{t["border"]}" strokeWidth={{1}} justify="center" items="center">'
        f'      <Icon name="{t["theme_icon"]}" size={{14}} color="{t["ink"]}" />'
        f'    </Frame>'
        f'    <Frame name="WinMin" w={{26}} h={{26}} rounded={{6}} justify="center" items="center">'
        f'      <Vector name="MinLine" w={{10}} h={{2}} d="M0 1 L10 1" stroke="{t["subtle"]}" strokeWidth={{1.35}} strokeCap="round" />'
        f'    </Frame>'
        f'    <Frame name="WinClose" w={{26}} h={{26}} rounded={{6}} justify="center" items="center">'
        f'      <Vector name="CloseX" w={{9}} h={{9}} d="M1 1 L8 8 M8 1 L1 8" stroke="{t["subtle"]}" strokeWidth={{1.35}} strokeCap="round" />'
        f'    </Frame>'
        f'  </Frame>'
        f'</Frame>'
    )


def toggle_row(t: dict, name: str, label: str, on: bool = True) -> str:
    track_bg = t["ink"] if on else t["track"]
    thumb_x = 19 if on else 3
    thumb_bg = t["inv"] if on else t["card"]
    return (
        f'<Frame name="{name}" w="fill" h={{30}} flex="row" justify="between" items="center">'
        f'  <Text font="Geist" weight="normal" size={{13.5}} color="{t["ink"]}">{label}</Text>'
        f'  <Frame name="{name}Switch" w={{38}} h={{22}} rounded={{11}} bg="{track_bg}">'
        f'    <Ellipse name="{name}Thumb" x={{{thumb_x}}} y={{3}} w={{16}} h={{16}} bg="{thumb_bg}" shadow="{t["thumb_shadow"]}" />'
        f'  </Frame>'
        f'</Frame>'
    )


def screen_01_setup(t: dict) -> str:
    return (
        f'<Frame name="Screen01_{t["name"]}" w={{{WIN_W}}} h={{{WIN_H}}} rounded={{16}} bg="{t["win"]}" stroke="{t["border"]}" strokeWidth={{1}} overflow="hidden" flex="col" shadow="{t["win_shadow"]}">'
        f'  {window_chrome(t, 1)}'
        f'  <Frame name="Body01" w="fill" grow={{1}} px={{36}} pt={{28}} pb={{22}} flex="col">'
        # Title block
        f'    <Frame name="Heading01" w="fill" flex="col" gap={{6}}>'
        f'      <Text font="Geist" weight="semibold" size={{26}} letterSpacing={{-0.7}} lineHeight={{32}} color="{t["ink"]}">Yo, let&apos;s link this laptop</Text>'
        f'      <Text font="Geist" weight="normal" size={{13.5}} lineHeight={{20}} color="{t["muted"]}">Two clicks and you&apos;re done. Nothing weird gets shared.</Text>'
        f'    </Frame>'
        f'    <Frame name="SpacerTop" w="fill" h={{24}} />'
        # Field 1: Laptop name
        f'    <Frame name="FieldName" w="fill" flex="col" gap={{7}}>'
        f'      <Text font="Geist" weight="medium" size={{12}} color="{t["muted"]}">Laptop name</Text>'
        f'      <Frame name="InputName" w="fill" h={{42}} rounded={{10}} bg="{t["card"]}" stroke="{t["strong"]}" strokeWidth={{1}} px={{14}} flex="row" justify="between" items="center" shadow="{t["card_shadow"]}">'
        f'        <Frame name="InputLeft" flex="row" gap={{10}} items="center">'
        f'          <Icon name="lucide:laptop" size={{15}} color="{t["subtle"]}" />'
        f'          <Frame name="InputValue" flex="row" gap={{2}} items="center">'
        f'            <Text font="Geist Mono" weight="medium" size={{14}} letterSpacing={{-0.2}} color="{t["ink"]}">spain-1</Text>'
        f'            <Rectangle name="Caret" w={{1.5}} h={{16}} bg="{t["ink"]}" />'
        f'          </Frame>'
        f'        </Frame>'
        f'        <Ellipse name="ReadyDot" w={{6}} h={{6}} bg="{t["ink"]}" />'
        f'      </Frame>'
        f'    </Frame>'
        f'    <Frame name="SpacerF" w="fill" h={{16}} />'
        # Field 2: Folders
        f'    <Frame name="FieldFolders" w="fill" flex="col" gap={{8}}>'
        f'      <Text font="Geist" weight="medium" size={{12}} color="{t["muted"]}">Folders I can open</Text>'
        f'      <Frame name="FolderChips" w="fill" flex="row" gap={{8}} items="center">'
        f'        <Frame name="ChipWork" h={{34}} px={{12}} rounded={{8}} bg="{t["chip"]}" stroke="{t["border"]}" strokeWidth={{1}} flex="row" gap={{7}} items="center">'
        f'          <Icon name="lucide:folder" size={{13}} color="{t["ink"]}" />'
        f'          <Text font="Geist Mono" weight="medium" size={{12.5}} color="{t["ink"]}">work</Text>'
        f'        </Frame>'
        f'        <Frame name="ChipExports" h={{34}} px={{12}} rounded={{8}} bg="{t["chip"]}" stroke="{t["border"]}" strokeWidth={{1}} flex="row" gap={{7}} items="center">'
        f'          <Icon name="lucide:folder" size={{13}} color="{t["ink"]}" />'
        f'          <Text font="Geist Mono" weight="medium" size={{12.5}} color="{t["ink"]}">exports</Text>'
        f'        </Frame>'
        f'        <Frame name="ChipAdd" h={{34}} px={{12}} rounded={{8}} bg="{t["card"]}" stroke="{t["strong"]}" strokeWidth={{1}} strokeDash={{[3, 3]}} flex="row" gap={{6}} items="center">'
        f'          <Icon name="lucide:plus" size={{13}} color="{t["muted"]}" />'
        f'          <Text font="Geist" weight="medium" size={{12.5}} color="{t["muted"]}">Pick another folder</Text>'
        f'        </Frame>'
        f'      </Frame>'
        f'    </Frame>'
        # Hairline divider
        f'    <Frame name="SpacerDiv1" w="fill" h={{18}} />'
        f'    <Rectangle name="Divider01" w="fill" h={{1}} bg="{t["border"]}" />'
        f'    <Frame name="SpacerDiv2" w="fill" h={{14}} />'
        # Toggles
        f'    <Frame name="Toggles01" w="fill" flex="col" gap={{8}}>'
        f'      {toggle_row(t, "ToggleAwake", "Keep it awake when plugged in", True)}'
        f'      {toggle_row(t, "ToggleBoss", "Only let my boss connect", True)}'
        f'    </Frame>'
        # Push CTA cleanly to bottom
        f'    <Frame name="FlexPush01" w="fill" grow={{1}} />'
        f'    <Frame name="Actions01" w="fill" flex="col" gap={{10}} items="center">'
        f'      <Frame name="PrimaryCTA01" w="fill" h={{46}} rounded={{11}} bg="{t["ink"]}" flex="row" gap={{8}} justify="center" items="center">'
        f'        <Text font="Geist" weight="semibold" size={{14}} letterSpacing={{-0.1}} color="{t["inv"]}">Set it up</Text>'
        f'        <Icon name="lucide:arrow-right" size={{15}} color="{t["inv"]}" />'
        f'      </Frame>'
        f'      <Text font="Geist" weight="normal" size={{12}} color="{t["subtle"]}">Takes about 10 seconds · Easy to undo anytime</Text>'
        f'    </Frame>'
        f'  </Frame>'
        f'</Frame>'
    )


def stage_row(t: dict, idx: int, label: str, state: str) -> str:
    if state == "done":
        marker = (
            f'<Frame name="StageMark{idx}" w={{16}} h={{16}} rounded={{8}} bg="{t["ink"]}" justify="center" items="center">'
            f'  <Icon name="lucide:check" size={{10}} color="{t["inv"]}" />'
            f'</Frame>'
        )
        fg = t["muted"]
        wt = "normal"
    elif state == "active":
        marker = (
            f'<Frame name="StageMark{idx}" w={{16}} h={{16}} rounded={{8}} stroke="{t["ink"]}" strokeWidth={{1.5}} justify="center" items="center">'
            f'  <Ellipse name="ActiveCore{idx}" w={{6}} h={{6}} bg="{t["ink"]}" />'
            f'</Frame>'
        )
        fg = t["ink"]
        wt = "medium"
    else:
        marker = f'<Ellipse name="StageMark{idx}" w={{16}} h={{16}} stroke="{t["ring"]}" strokeWidth={{1.25}} />'
        fg = t["subtle"]
        wt = "normal"

    return (
        f'<Frame name="StageRow{idx}" w="fill" h={{24}} flex="row" gap={{12}} items="center">'
        f'  {marker}'
        f'  <Text font="Geist" weight="{wt}" size={{13.5}} color="{fg}">{label}</Text>'
        f'</Frame>'
    )


def screen_02_working(t: dict) -> str:
    return (
        f'<Frame name="Screen02_{t["name"]}" w={{{WIN_W}}} h={{{WIN_H}}} rounded={{16}} bg="{t["win"]}" stroke="{t["border"]}" strokeWidth={{1}} overflow="hidden" flex="col" shadow="{t["win_shadow"]}">'
        f'  {window_chrome(t, 2)}'
        f'  <Frame name="Body02" w="fill" grow={{1}} px={{36}} pt={{24}} pb={{20}} flex="col" items="center">'
        # Sculptural two-circle link mark
        f'    {mono_mark_hero(t)}'
        f'    <Frame name="SpacerH" w="fill" h={{12}} />'
        f'    <Text font="Geist" weight="semibold" size={{25}} letterSpacing={{-0.7}} lineHeight={{30}} textAlign="center" color="{t["ink"]}">Doing my thing…</Text>'
        f'    <Frame name="SpacerSub" w="fill" h={{5}} />'
        f'    <Text font="Geist" weight="normal" size={{13.5}} lineHeight={{20}} textAlign="center" color="{t["muted"]}">Hang tight bro, takes like 10 seconds.</Text>'
        f'    <Frame name="SpacerBar" w="fill" h={{22}} />'
        # Dead-centered razor-thin 2px progress bar + crisp 72% readout directly beneath
        f'    <Frame name="ProgressWrap" w={{308}} flex="col" gap={{9}} items="center">'
        f'      <Frame name="ProgressTrack" w={{308}} h={{2}} rounded={{1}} bg="{t["track"]}">'
        f'        <Rectangle name="ProgressFill" x={{0}} y={{0}} w={{222}} h={{2}} rounded={{1}} bg="{t["ink"]}" />'
        f'        <Ellipse name="ProgressHead" x={{219}} y={{-2}} w={{6}} h={{6}} bg="{t["ink"]}" />'
        f'      </Frame>'
        f'      <Text font="Geist Mono" weight="medium" size={{12}} fontFeatures={{{{ tnum: true }}}} color="{t["muted"]}">72%</Text>'
        f'    </Frame>'
        f'    <Frame name="SpacerList" w="fill" h={{22}} />'
        # 4 clean monochrome status lines, optically centered under headline
        f'    <Frame name="StageList" w="hug" flex="col" gap={{9}}>'
        f'      {stage_row(t, 1, "Unpacking the app", "done")}'
        f'      {stage_row(t, 2, "Locking your stuff", "done")}'
        f'      {stage_row(t, 3, "Connecting the private line", "active")}'
        f'      {stage_row(t, 4, "Double-checking everything", "pending")}'
        f'    </Frame>'
        f'    <Frame name="FlexPush02" w="fill" grow={{1}} />'
        f'    <Frame name="Footer02" w="fill" flex="row" justify="between" items="center" pt={{14}} strokeWeights={{{{ top: 1 }}}} stroke="{t["border"]}">'
        f'      <Text font="Geist" weight="normal" size={{12}} color="{t["subtle"]}">Keep this window open for a sec.</Text>'
        f'      <Frame name="CancelBtn" h={{28}} px={{12}} rounded={{7}} bg="{t["win"]}" stroke="{t["strong"]}" strokeWidth={{1}} justify="center" items="center">'
        f'        <Text font="Geist" weight="medium" size={{12}} color="{t["muted"]}">Cancel</Text>'
        f'      </Frame>'
        f'    </Frame>'
        f'  </Frame>'
        f'</Frame>'
    )


def screen_03_done(t: dict) -> str:
    return (
        f'<Frame name="Screen03_{t["name"]}" w={{{WIN_W}}} h={{{WIN_H}}} rounded={{16}} bg="{t["win"]}" stroke="{t["border"]}" strokeWidth={{1}} overflow="hidden" flex="col" shadow="{t["win_shadow"]}">'
        f'  {window_chrome(t, 3)}'
        f'  <Frame name="Body03" w="fill" grow={{1}} px={{36}} pt={{30}} pb={{26}} flex="col">'
        # Minimal monochrome check badge
        f'    <Frame name="DoneBadge" w={{32}} h={{32}} rounded={{16}} bg="{t["ink"]}" justify="center" items="center">'
        f'      <Icon name="lucide:check" size={{16}} color="{t["inv"]}" />'
        f'    </Frame>'
        f'    <Frame name="SpacerBadge" w="fill" h={{16}} />'
        f'    <Frame name="Heading03" w="fill" flex="col" gap={{6}}>'
        f'      <Text font="Geist" weight="semibold" size={{26}} letterSpacing={{-0.7}} lineHeight={{32}} color="{t["ink"]}">You&apos;re all set, bro</Text>'
        f'      <Text font="Geist" weight="normal" size={{13.5}} lineHeight={{20}} color="{t["muted"]}">Send the secret code to your boss and you&apos;re good to go.</Text>'
        f'    </Frame>'
        f'    <Frame name="SpacerCard" w="fill" h={{24}} />'
        # Subtle framed B&W keycard
        f'    <Frame name="Keycard" w="fill" rounded={{12}} bg="{t["card"]}" stroke="{t["strong"]}" strokeWidth={{1}} overflow="hidden" flex="col" shadow="{t["card_shadow"]}">'
        f'      <Frame name="KeycardTop" w="fill" h={{42}} px={{18}} flex="row" justify="between" items="center" strokeWeights={{{{ bottom: 1 }}}} stroke="{t["border"]}">'
        f'        <Frame name="CardHost" flex="row" gap={{9}} items="center">'
        f'          {mono_mark_mini(f"CardMark{t["name"]}", t["ink"], 13)}'
        f'          <Text font="Geist Mono" weight="medium" size={{13}} color="{t["ink"]}">spain-1</Text>'
        f'        </Frame>'
        f'        <Frame name="CardStatus" flex="row" gap={{7}} items="center">'
        f'          <Ellipse name="StatusDot" w={{7}} h={{7}} bg="{t["ink"]}" />'
        f'          <Text font="Geist" weight="medium" size={{12}} color="{t["ink"]}">Ready</Text>'
        f'        </Frame>'
        f'      </Frame>'
        f'      <Frame name="KeycardBody" w="fill" px={{18}} py={{16}} flex="col" gap={{8}}>'
        f'        <Text font="Geist" weight="medium" size={{12}} color="{t["muted"]}">Secret code</Text>'
        f'        <Frame name="SecretRow" w="fill" flex="row" justify="between" items="center">'
        f'          <Text font="Geist Mono" weight="medium" size={{22}} letterSpacing={{0.8}} fontFeatures={{{{ tnum: true }}}} color="{t["ink"]}">9f4c ···· a81e</Text>'
        f'          <Frame name="ShowBtn" h={{28}} px={{10}} rounded={{7}} bg="{t["chip"]}" stroke="{t["border"]}" strokeWidth={{1}} flex="row" gap={{5}} items="center">'
        f'            <Icon name="lucide:eye" size={{13}} color="{t["ink"]}" />'
        f'            <Text font="Geist" weight="medium" size={{12}} color="{t["ink"]}">Show</Text>'
        f'          </Frame>'
        f'        </Frame>'
        f'        <Text font="Geist" weight="normal" size={{12}} color="{t["subtle"]}">Shown once. Save it or send it straight over.</Text>'
        f'      </Frame>'
        f'    </Frame>'
        f'    <Frame name="SpacerCopy" w="fill" h={{12}} />'
        # Clean 2-button copy row
        f'    <Frame name="CopyRow" w="fill" flex="row" gap={{10}}>'
        f'      <Frame name="CopyCodeBtn" grow={{1}} h={{40}} rounded={{10}} bg="{t["card"]}" stroke="{t["strong"]}" strokeWidth={{1}} flex="row" gap={{7}} justify="center" items="center">'
        f'        <Icon name="lucide:copy" size={{14}} color="{t["ink"]}" />'
        f'        <Text font="Geist" weight="medium" size={{13}} color="{t["ink"]}">Copy secret code</Text>'
        f'      </Frame>'
        f'      <Frame name="CopyLinkBtn" grow={{1}} h={{40}} rounded={{10}} bg="{t["card"]}" stroke="{t["strong"]}" strokeWidth={{1}} flex="row" gap={{7}} justify="center" items="center">'
        f'        <Icon name="lucide:link-2" size={{14}} color="{t["ink"]}" />'
        f'        <Text font="Geist" weight="medium" size={{13}} color="{t["ink"]}">Copy link</Text>'
        f'      </Frame>'
        f'    </Frame>'
        f'    <Frame name="FlexPush03" w="fill" grow={{1}} />'
        # Quiet link + primary Done CTA
        f'    <Frame name="Actions03" w="fill" flex="row" justify="between" items="center">'
        f'      <Frame name="OpenLiveLink" h={{36}} px={{2}} flex="row" gap={{5}} items="center">'
        f'        <Text font="Geist" weight="medium" size={{13.5}} color="{t["muted"]}">Open live view</Text>'
        f'        <Icon name="lucide:arrow-up-right" size={{14}} color="{t["muted"]}" />'
        f'      </Frame>'
        f'      <Frame name="DoneBtn" w={{128}} h={{44}} rounded={{11}} bg="{t["ink"]}" justify="center" items="center">'
        f'        <Text font="Geist" weight="semibold" size={{14}} letterSpacing={{-0.1}} color="{t["inv"]}">Done</Text>'
        f'      </Frame>'
        f'    </Frame>'
        f'  </Frame>'
        f'</Frame>'
    )


def theme_board(t: dict) -> str:
    mode_label = "LIGHT MODE" if t["name"] == "Light" else "DARK MODE"
    swatches = [t["mat"], t["win"], t["card"], t["border"], t["subtle"], t["muted"], t["ink"]]
    swatch_nodes = "".join(
        f'<Rectangle name="Sw{i}" w={{10}} h={{10}} rounded={{2}} bg="{hx}" stroke="{t["strong"]}" strokeWidth={{0.6}} />'
        for i, hx in enumerate(swatches)
    )
    return (
        f'<Frame name="Mono{t["name"]}Board" w={{{BOARD_W}}} h={{{BOARD_H}}} bg="{t["mat"]}" px={{{PAD_X}}} pt={{40}} pb={{30}} flex="col">'
        # Quiet museum header bar
        f'  <Frame name="BoardHeader_{t["name"]}" w="fill" h={{32}} flex="row" justify="between" items="center">'
        f'    <Frame name="HeaderLeft_{t["name"]}" flex="row" gap={{12}} items="center">'
        f'      <Text font="Geist" weight="semibold" size={{14}} letterSpacing={{-0.2}} color="{t["ink"]}">antico</Text>'
        f'      <Rectangle name="HSep_{t["name"]}" w={{1}} h={{12}} bg="{t["strong"]}" />'
        f'      <Text font="Geist" weight="normal" size={{13}} color="{t["muted"]}">Pure Monochrome Installer</Text>'
        f'    </Frame>'
        f'    <Text font="Geist Mono" weight="medium" size={{12}} letterSpacing={{0.8}} color="{t["subtle"]}">{mode_label}  ·  580 × 500</Text>'
        f'  </Frame>'
        f'  <Frame name="GapTop_{t["name"]}" w="fill" h={{22}} />'
        # 3 installer windows side by side
        f'  <Frame name="WindowsRow_{t["name"]}" w="fill" h={{{WIN_H}}} flex="row" gap={{{GAP_X}}} items="center">'
        f'    {screen_01_setup(t)}'
        f'    {screen_02_working(t)}'
        f'    {screen_03_done(t)}'
        f'  </Frame>'
        f'  <Frame name="GapBot_{t["name"]}" w="fill" h={{16}} />'
        # Aligned step labels directly under each window
        f'  <Frame name="LabelsRow_{t["name"]}" w="fill" h={{28}} flex="row" gap={{{GAP_X}}} items="center">'
        f'    <Frame name="Lbl1_{t["name"]}" w={{{WIN_W}}} flex="row" justify="between" items="center">'
        f'      <Text font="Geist Mono" weight="medium" size={{12}} letterSpacing={{0.4}} color="{t["subtle"]}">01 — SETUP</Text>'
        f'      <Text font="Geist" weight="normal" size={{12}} color="{t["subtle"]}">Name, folders, two toggles</Text>'
        f'    </Frame>'
        f'    <Frame name="Lbl2_{t["name"]}" w={{{WIN_W}}} flex="row" justify="between" items="center">'
        f'      <Text font="Geist Mono" weight="medium" size={{12}} letterSpacing={{0.4}} color="{t["subtle"]}">02 — WORKING</Text>'
        f'      <Text font="Geist" weight="normal" size={{12}} color="{t["subtle"]}">Calm link mark, 4 steps</Text>'
        f'    </Frame>'
        f'    <Frame name="Lbl3_{t["name"]}" w={{{WIN_W}}} flex="row" justify="between" items="center">'
        f'      <Text font="Geist Mono" weight="medium" size={{12}} letterSpacing={{0.4}} color="{t["subtle"]}">03 — DONE</Text>'
        f'      <Text font="Geist" weight="normal" size={{12}} color="{t["subtle"]}">One-time code, copy, done</Text>'
        f'    </Frame>'
        f'  </Frame>'
        f'</Frame>'
    )


def build_jsx() -> str:
    return (
        f'<Frame name="MonoGallerySheet" w={{{BOARD_W}}} h={{{BOARD_H * 2}}} flex="col" bg="#EFEFEF">'
        f'  {theme_board(LIGHT)}'
        f'  {theme_board(DARK)}'
        f'</Frame>'
    )


def assert_pure_monochrome(jsx: str) -> None:
    hexes = re.findall(r"#([0-9A-Fa-f]{6})(?:[0-9A-Fa-f]{2})?", jsx)
    bad = []
    for h in sorted(set(hexes)):
        r, g, b = h[0:2], h[2:4], h[4:6]
        if not (r.lower() == g.lower() == b.lower()):
            bad.append("#" + h)
    if bad:
        raise SystemExit(f"NON-MONOCHROME HEX DETECTED: {bad}")
    print(f"Verified {len(set(hexes))} unique hex tokens — 100% pure B&W / neutral greyscale.")


def main() -> None:
    jsx = build_jsx()
    assert_pure_monochrome(jsx)

    OUT_JSX.write_text(jsx, encoding="utf-8")
    OUT_ARGS.write_text(json.dumps({"jsx": jsx, "x": 0, "y": 0}), encoding="utf-8")
    print(f"Wrote {OUT_JSX} ({len(jsx):,} bytes)")

    # 1. Fresh .fig from blank.html
    subprocess.check_call([OPENPENCIL, "import", str(BLANK_HTML), "-o", str(OUT_FIG)])

    # 2. Render JSX into .fig headlessly
    res = subprocess.check_output(
        [OPENPENCIL, "tool", "call", "render", str(OUT_FIG), "--args-file", str(OUT_ARGS), "-w", "--json"]
    ).decode()
    print("Render complete.")

    # 3. Find node IDs for sheet, light board, dark board
    tree = subprocess.check_output([OPENPENCIL, "tree", str(OUT_FIG), "--depth", "2", "--json"]).decode()
    data = json.loads(tree)

    ids = {}
    def walk(node):
        if isinstance(node, dict):
            name = node.get("name", "")
            nid = node.get("id", "")
            if name in ("MonoGallerySheet", "MonoLightBoard", "MonoDarkBoard") and nid:
                ids[name] = nid
            for ch in node.get("children", []) or []:
                walk(ch)
        elif isinstance(node, list):
            for el in node:
                walk(el)
    walk(data)
    print("Node IDs:", ids)

    # 4. Export all 3 PNGs at 2x scale
    subprocess.check_call([OPENPENCIL, "export", str(OUT_FIG), "--node", ids["MonoGallerySheet"], "-s", "2", "-o", str(OUT_PNG_ALL)])
    subprocess.check_call([OPENPENCIL, "export", str(OUT_FIG), "--node", ids["MonoLightBoard"], "-s", "2", "-o", str(OUT_PNG_LIGHT)])
    subprocess.check_call([OPENPENCIL, "export", str(OUT_FIG), "--node", ids["MonoDarkBoard"], "-s", "2", "-o", str(OUT_PNG_DARK)])

    # 5. Report sizes
    for p in (OUT_FIG, OUT_PNG_ALL, OUT_PNG_LIGHT, OUT_PNG_DARK):
        print(f"  {p.name}: {p.stat().st_size / 1024:.1f} KB")


if __name__ == "__main__":
    main()
