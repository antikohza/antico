#!/usr/bin/env python3
"""Generate Concept B — FLIGHT DECK HTML/SVG for OpenPencil import."""
from pathlib import Path
import re

ROOT = Path("/Users/kohza/Documents/Antimatter/antico/design")
RADAR_SVG_PATH = ROOT / "art" / "atc_radar.svg"
OUT_HTML = ROOT / "jsx" / "concept_b_flightdeck.html"
OUT_HTML.parent.mkdir(parents=True, exist_ok=True)


def load_radar_svg(locked: bool = False, size: int = 272) -> str:
    raw = RADAR_SVG_PATH.read_text(encoding="utf-8").strip()
    if locked:
        raw = raw.replace("#F5A623", "#4BD17E")
        raw = raw.replace('stroke="#2D362F" stroke-width="1.5"', 'stroke="#2E543D" stroke-width="1.5"')
        raw = raw.replace('stroke="#3B4736" stroke-width="1.2"', 'stroke="#38664A" stroke-width="1.2"')
        raw = raw.replace('fill="#182017"', 'fill="#132419"')
        raw = raw.replace('stroke="#2E3826"', 'stroke="#24402E"')
        raw = raw.replace('stroke="#394630"', 'stroke="#2F543D"')
        raw = raw.replace('fill="#0B0E0C"', 'fill="#09110C"')
    raw = re.sub(r'width="280"\s+height="280"', f'width="{size}" height="{size}"', raw, count=1)
    return raw


def hex_screw_svg(size: int = 9) -> str:
    return (
        f'<svg width="{size}" height="{size}" viewBox="0 0 12 12" xmlns="http://www.w3.org/2000/svg">'
        '<circle cx="6" cy="6" r="5" fill="#1D231E" stroke="#39443A" stroke-width="1"/>'
        '<polygon points="8.3,7.3 6,8.6 3.7,7.3 3.7,4.7 6,3.4 8.3,4.7" fill="#0B0E0C" stroke="#4D5A4E" stroke-width="0.7"/>'
        '</svg>'
    )


def corner_screws(inset: int = 7) -> str:
    s = hex_screw_svg(9)
    return (
        f'<div style="position:absolute;top:{inset}px;left:{inset}px;width:9px;height:9px;">{s}</div>'
        f'<div style="position:absolute;top:{inset}px;right:{inset}px;width:9px;height:9px;">{s}</div>'
        f'<div style="position:absolute;bottom:{inset}px;left:{inset}px;width:9px;height:9px;">{s}</div>'
        f'<div style="position:absolute;bottom:{inset}px;right:{inset}px;width:9px;height:9px;">{s}</div>'
    )


def stencil_logo_svg(color: str = "#F5A623") -> str:
    return (
        '<svg width="18" height="18" viewBox="0 0 18 18" xmlns="http://www.w3.org/2000/svg">'
        f'<rect x="1" y="1" width="16" height="16" rx="2" fill="#0A0D0B" stroke="{color}" stroke-width="1.2"/>'
        f'<polygon points="9,3.5 14,13.5 4,13.5" fill="none" stroke="{color}" stroke-width="1.2"/>'
        f'<circle cx="9" cy="10.2" r="1.4" fill="{color}"/>'
        '</svg>'
    )


def arrow_svg(color: str = "#1E7A45") -> str:
    return (
        '<svg width="26" height="10" viewBox="0 0 26 10" xmlns="http://www.w3.org/2000/svg">'
        f'<line x1="1" y1="5" x2="19" y2="5" stroke="{color}" stroke-width="1.8" stroke-linecap="round"/>'
        f'<polygon points="25,5 17.5,1.2 17.5,8.8" fill="{color}"/>'
        '</svg>'
    )


def badge(text: str, bg: str, border: str, fg: str, font: str = "Space Mono", size: int = 8, px: int = 7, py: int = 3) -> str:
    # Always use display:flex so OpenPencil HTML importer preserves exact font, color & centered alignment
    return (
        f'<div style="background:{bg};border:1px solid {border};border-radius:2px;'
        f'display:flex;flex-direction:row;justify-content:center;align-items:center;'
        f'padding:{py}px {px}px;box-sizing:border-box;">'
        f'<span style="font-family:\'{font}\';font-size:{size}px;font-weight:700;letter-spacing:0.4px;color:{fg};white-space:nowrap;">{text}</span>'
        '</div>'
    )


def jack_svg(ring_color: str = "#C7A65B", active_color: str | None = None, side: str = "left") -> str:
    led_cx = 4 if side == "left" else 34
    jack_cx = 20 if side == "left" else 18
    led_fill = active_color if active_color else "#242925"
    led_stroke = active_color if active_color else "#3E4A40"
    return (
        f'<svg width="38" height="28" viewBox="0 0 38 28" xmlns="http://www.w3.org/2000/svg">'
        f'<circle cx="{led_cx}" cy="14" r="2.6" fill="{led_fill}" stroke="{led_stroke}" stroke-width="0.7"/>'
        f'<polygon points="{jack_cx+11.2},14 {jack_cx+5.6},23.7 {jack_cx-5.6},23.7 {jack_cx-11.2},14 {jack_cx-5.6},4.3 {jack_cx+5.6},4.3" '
        'fill="#222923" stroke="#4F5C51" stroke-width="1"/>'
        f'<circle cx="{jack_cx}" cy="14" r="8.2" fill="#141915" stroke="{ring_color}" stroke-width="1.8"/>'
        f'<circle cx="{jack_cx}" cy="14" r="5.1" fill="#050706"/>'
        f'<circle cx="{jack_cx}" cy="14" r="3.4" fill="#0B0E0C" stroke="#2D362F" stroke-width="0.6"/>'
        '</svg>'
    )


def patch_cables_svg() -> str:
    # Measured from OpenPencil scene tree inside Patch-Field (460px inner width -> wrapper at left:117px, top:1px)
    # Left bore center = x=123 -> local x=6
    # Right bore center = x=341 -> local x=224
    # Rows (height 164, pad 2 top/bot, 4 rows x 40px): centers at local y=22, 62, 102, 142
    def cable(y1: int, y2: int, sag: int, color: str, hi: str, plugged: bool = True) -> str:
        mx = 115
        my = max(y1, y2) + sag
        if not plugged:
            return (
                f'<path d="M 6,{y1} C 74,{y1+22} 148,{y2+24} 206,{y2+2}" '
                f'fill="none" stroke="#B3842B" stroke-width="2.2" stroke-dasharray="6 5" stroke-linecap="round"/>'
                f'<circle cx="206" cy="{y2+2}" r="4.0" fill="#1C1912" stroke="#F5A623" stroke-width="1.2"/>'
                f'<circle cx="6" cy="{y1}" r="5.0" fill="#1C1912" stroke="#F5A623" stroke-width="1.4"/>'
            )
        return (
            f'<path d="M 6,{y1+4} Q {mx},{my+6} 224,{y2+4}" fill="none" stroke="#050706" stroke-opacity="0.58" stroke-width="5.6" stroke-linecap="round"/>'
            f'<path d="M 6,{y1} Q {mx},{my} 224,{y2}" fill="none" stroke="{color}" stroke-width="4.2" stroke-linecap="round"/>'
            f'<path d="M 6,{y1-1} Q {mx},{my-1.4} 224,{y2-1}" fill="none" stroke="{hi}" stroke-width="1.1" stroke-opacity="0.72" stroke-linecap="round"/>'
            f'<circle cx="6" cy="{y1}" r="5.6" fill="#1E241F" stroke="{color}" stroke-width="1.8"/>'
            f'<circle cx="6" cy="{y1}" r="2.1" fill="#0A0D0B"/>'
            f'<circle cx="224" cy="{y2}" r="5.6" fill="#1E241F" stroke="{color}" stroke-width="1.8"/>'
            f'<circle cx="224" cy="{y2}" r="2.1" fill="#0A0D0B"/>'
        )

    return (
        '<svg width="232" height="164" viewBox="0 0 232 164" xmlns="http://www.w3.org/2000/svg">'
        '<line x1="6" y1="22" x2="224" y2="22" stroke="#222A23" stroke-width="1" stroke-dasharray="2 4"/>'
        '<line x1="6" y1="62" x2="224" y2="62" stroke="#222A23" stroke-width="1" stroke-dasharray="2 4"/>'
        '<line x1="6" y1="102" x2="224" y2="102" stroke="#222A23" stroke-width="1" stroke-dasharray="2 4"/>'
        '<line x1="6" y1="142" x2="224" y2="142" stroke="#222A23" stroke-width="1" stroke-dasharray="2 4"/>'
        + cable(142, 142, 16, "#8C6726", "#F5A623", plugged=False)
        + cable(102, 102, 24, "#C7C9B4", "#EAECE0", plugged=True)
        + cable(62, 62, 30, "#4BD17E", "#8FF0B3", plugged=True)
        + cable(22, 22, 36, "#F5A623", "#FFD078", plugged=True)
        + '</svg>'
    )


def guarded_toggle_closed_svg() -> str:
    stripes = []
    for i in range(-2, 10):
        x = i * 16
        stripes.append(
            f'<polygon points="{x},12 {x+8},12 {x-10},60 {x-18},60" fill="#2A0C09" fill-opacity="0.72"/>'
        )
    stripe_group = "".join(stripes)
    return (
        '<svg width="196" height="92" viewBox="0 0 196 92" xmlns="http://www.w3.org/2000/svg">'
        '<rect x="2" y="2" width="192" height="88" rx="4" fill="#121613" stroke="#39443A" stroke-width="1.2"/>'
        '<circle cx="10" cy="10" r="2.6" fill="#242B25" stroke="#515F53" stroke-width="0.7"/>'
        '<circle cx="186" cy="10" r="2.6" fill="#242B25" stroke="#515F53" stroke-width="0.7"/>'
        '<circle cx="10" cy="82" r="2.6" fill="#242B25" stroke="#515F53" stroke-width="0.7"/>'
        '<circle cx="186" cy="82" r="2.6" fill="#242B25" stroke="#515F53" stroke-width="0.7"/>'
        '<rect x="52" y="5" width="92" height="8" rx="2" fill="#3B423B" stroke="#6E7A6E" stroke-width="0.9"/>'
        '<circle cx="60" cy="9" r="1.7" fill="#C7A65B"/>'
        '<circle cx="136" cy="9" r="1.7" fill="#C7A65B"/>'
        '<rect x="64" y="24" width="68" height="36" rx="3" fill="#070908" stroke="#2D362F" stroke-width="1"/>'
        '<circle cx="98" cy="42" r="11" fill="#202621" stroke="#6D7A6E" stroke-width="1.2"/>'
        '<rect x="92" y="38" width="12" height="18" rx="4" fill="#9AA498" stroke="#E4E6DC" stroke-width="0.8"/>'
        '<rect x="36" y="12" width="124" height="48" rx="3" fill="#D93829" fill-opacity="0.88" stroke="#FF7B6E" stroke-width="1.2"/>'
        + stripe_group
        + '<rect x="3" y="11" width="32.4" height="50" fill="#121613"/>'
        '<rect x="160.6" y="11" width="32.4" height="50" fill="#121613"/>'
        '<circle cx="10" cy="10" r="2.6" fill="#242B25" stroke="#515F53" stroke-width="0.7"/>'
        '<circle cx="186" cy="10" r="2.6" fill="#242B25" stroke="#515F53" stroke-width="0.7"/>'
        '<rect x="36" y="12" width="124" height="48" rx="3" fill="none" stroke="#F06A5E" stroke-width="1.4"/>'
        '<rect x="36" y="54" width="124" height="6" rx="1" fill="#9A2016" stroke="#FF8B80" stroke-width="0.8"/>'
        '<rect x="78" y="60" width="40" height="7" rx="2" fill="#D93829" stroke="#F06A5E" stroke-width="0.8"/>'
        '<rect x="54" y="25" width="88" height="22" rx="2" fill="#170806" stroke="#F5A623" stroke-width="1"/>'
        '<rect x="26" y="75" width="14" height="5" rx="1" fill="#4BD17E" fill-opacity="0.32" stroke="#4BD17E" stroke-width="0.7"/>'
        '<rect x="156" y="75" width="14" height="5" rx="1" fill="#F5A623" fill-opacity="0.32" stroke="#F5A623" stroke-width="0.7"/>'
        '</svg>'
    )


def guarded_toggle_open_svg() -> str:
    return (
        '<svg width="124" height="74" viewBox="0 0 124 74" xmlns="http://www.w3.org/2000/svg">'
        '<rect x="1" y="1" width="122" height="72" rx="4" fill="#121613" stroke="#2E543D" stroke-width="1.2"/>'
        '<polygon points="24,6 100,6 94,20 30,20" fill="#B82B1E" stroke="#F06A5E" stroke-width="1.1"/>'
        '<polygon points="36,6 44,6 40,20 32,20" fill="#2A0C09" fill-opacity="0.75"/>'
        '<polygon points="56,6 64,6 60,20 52,20" fill="#2A0C09" fill-opacity="0.75"/>'
        '<polygon points="76,6 84,6 80,20 72,20" fill="#2A0C09" fill-opacity="0.75"/>'
        '<rect x="28" y="19" width="68" height="5" rx="1" fill="#3B423B" stroke="#7A877B" stroke-width="0.8"/>'
        '<rect x="34" y="27" width="56" height="39" rx="3" fill="#070908" stroke="#2D362F" stroke-width="1"/>'
        '<polygon points="74,48 68,58.4 56,58.4 50,48 56,37.6 68,37.6" fill="#2A312B" stroke="#8C998D" stroke-width="1"/>'
        '<circle cx="62" cy="48" r="7.5" fill="#141915" stroke="#4BD17E" stroke-width="1.2"/>'
        '<polygon points="57,48 67,48 69,26 55,26" fill="#A9B3A7" stroke="#E4E6DC" stroke-width="0.9"/>'
        '<rect x="54" y="23" width="16" height="7" rx="3" fill="#4BD17E" stroke="#B6F7CE" stroke-width="0.8"/>'
        '<circle cx="17" cy="47" r="4" fill="#4BD17E" stroke="#B6F7CE" stroke-width="0.8"/>'
        '<circle cx="107" cy="47" r="4" fill="#4BD17E" stroke="#B6F7CE" stroke-width="0.8"/>'
        '</svg>'
    )


def annunciator_lamp(label: str, state: str, sub: str) -> str:
    if state == "green":
        bg = "#11281B"
        border = "#4BD17E"
        fg = "#4BD17E"
        bar = "#4BD17E"
        sub_c = "#8EDBA9"
    elif state == "amber":
        bg = "#2A1E0A"
        border = "#F5A623"
        fg = "#F5A623"
        bar = "#F5A623"
        sub_c = "#E6BF73"
    else:
        # Clearly dark/inactive housing while meeting WCAG AA contrast (>=4.5:1)
        bg = "#111512"
        border = "#28312A"
        fg = "#808E81"
        bar = "#2A322B"
        sub_c = "#7A877B"
    return (
        f'<div style="width:118px;height:40px;background:{bg};border:1px solid {border};border-radius:3px;'
        'display:flex;flex-direction:column;justify-content:space-between;padding:5px 8px 4px 8px;box-sizing:border-box;">'
        f'<div style="display:flex;flex-direction:row;justify-content:space-between;align-items:center;">'
        f'<span style="font-family:\'Monaspace Krypton\';font-size:11px;font-weight:700;letter-spacing:0.8px;color:{fg};">{label}</span>'
        f'<div style="width:16px;height:4px;background:{bar};border-radius:1px;"></div>'
        '</div>'
        f'<span style="font-family:\'Space Mono\';font-size:8px;letter-spacing:0.4px;color:{sub_c};">{sub}</span>'
        '</div>'
    )


def build_screen_01() -> str:
    radar_svg = load_radar_svg(locked=False, size=272)
    lamps = "".join([
        annunciator_lamp("PWR", "green", "AC-LOCK OK"),
        annunciator_lamp("MESH", "amber", "TS PROBE"),
        annunciator_lamp("ACL", "off", "PENDING"),
        annunciator_lamp("TLS", "off", "PORT 443"),
        annunciator_lamp("SVC", "off", "DAEMON"),
        annunciator_lamp("SYNC", "off", "HEALTHZ"),
    ])

    def jack_row(l_lbl: str, l_sub: str, r_lbl: str, r_sub: str, l_ring: str, r_ring: str, l_led: str | None, r_led: str | None) -> str:
        return (
            '<div style="display:flex;flex-direction:row;justify-content:space-between;align-items:center;height:40px;">'
            '<div style="display:flex;flex-direction:row;align-items:center;gap:6px;width:128px;">'
            '<div style="display:flex;flex-direction:column;align-items:flex-end;width:84px;">'
            f'<span style="font-family:\'Space Grotesk\';font-size:10px;font-weight:700;letter-spacing:0.4px;color:#E4E6DC;">{l_lbl}</span>'
            f'<span style="font-family:\'IBM Plex Mono\';font-size:8px;color:#8A9486;">{l_sub}</span>'
            '</div>'
            f'<div style="width:38px;height:28px;">{jack_svg(l_ring, l_led, "left")}</div>'
            '</div>'
            '<div style="display:flex;flex-direction:row;align-items:center;gap:6px;width:136px;">'
            f'<div style="width:38px;height:28px;">{jack_svg(r_ring, r_led, "right")}</div>'
            '<div style="display:flex;flex-direction:column;align-items:flex-start;width:92px;">'
            f'<span style="font-family:\'Space Grotesk\';font-size:10px;font-weight:700;letter-spacing:0.4px;color:#E4E6DC;">{r_lbl}</span>'
            f'<span style="font-family:\'IBM Plex Mono\';font-size:8px;color:#8A9486;">{r_sub}</span>'
            '</div>'
            '</div>'
            '</div>'
        )

    return f'''
    <div id="Screen-01-Transponder-Patch" style="position:relative;width:920px;height:620px;background:#0D100E;border:1px solid #2D362F;border-radius:6px;display:flex;flex-direction:column;padding:12px 14px;gap:10px;box-sizing:border-box;overflow:hidden;">
      <!-- Top Avionics Bezel Bar -->
      <div style="position:relative;width:892px;height:44px;background:#171C18;border:1px solid #2D362F;border-radius:4px;display:flex;flex-direction:row;justify-content:space-between;align-items:center;padding:0 24px;box-sizing:border-box;">
        {corner_screws(6)}
        <div style="display:flex;flex-direction:row;align-items:center;gap:12px;">
          <div style="width:18px;height:18px;">{stencil_logo_svg("#F5A623")}</div>
          <span style="font-family:'Monaspace Krypton';font-size:14px;font-weight:700;letter-spacing:0.6px;color:#E4E6DC;width:128px;">FLIGHT DECK</span>
          <div style="width:1px;height:16px;background:#3B473D;"></div>
          <span style="font-family:'Space Mono';font-size:10px;letter-spacing:0.4px;color:#9AA496;">B-01 // TRANSPONDER &amp; PATCH</span>
        </div>
        <div style="display:flex;flex-direction:row;align-items:center;gap:8px;">
          <div style="background:#0A0D0B;border:1px solid #4A3D1D;border-radius:2px;padding:4px 8px;display:flex;flex-direction:row;align-items:center;gap:6px;">
            <span style="font-family:'Space Mono';font-size:9px;color:#8A9486;">SQK</span>
            <span style="font-family:'Monaspace Krypton';font-size:11px;font-weight:700;letter-spacing:0.6px;color:#F5A623;">7421</span>
          </div>
          {badge("PRE-FLIGHT", "#2A1E0A", "#F5A623", "#F5A623", "Space Mono", 9, 9, 4)}
        </div>
      </div>

      <!-- Annunciator Lamp Strip -->
      <div style="width:892px;height:54px;background:#171C18;border:1px solid #2D362F;border-radius:4px;display:flex;flex-direction:row;justify-content:space-between;align-items:center;padding:0 10px;gap:8px;box-sizing:border-box;">
        <div style="display:flex;flex-direction:row;align-items:center;gap:8px;">
          {lamps}
        </div>
        <div style="width:116px;height:40px;background:#1F2520;border:1px solid #4A574B;border-radius:3px;display:flex;flex-direction:column;justify-content:center;align-items:center;gap:2px;box-sizing:border-box;">
          <span style="font-family:'Space Grotesk';font-size:9px;font-weight:700;letter-spacing:0.8px;color:#E4E6DC;">LAMP TEST</span>
          <span style="font-family:'Space Mono';font-size:8px;color:#9AA496;">HOLD [T]</span>
        </div>
      </div>

      <!-- Main Dual-Bay Instrument Deck -->
      <div style="display:flex;flex-direction:row;gap:12px;width:892px;height:444px;">

        <!-- LEFT BAY: ATC RADAR SCOPE -->
        <div style="position:relative;width:376px;height:444px;background:#171C18;border:1px solid #2D362F;border-radius:4px;display:flex;flex-direction:column;padding:12px 14px;gap:10px;box-sizing:border-box;">
          {corner_screws(7)}
          <div style="display:flex;flex-direction:row;justify-content:space-between;align-items:center;padding:0 12px;">
            <span style="font-family:'Space Grotesk';font-size:10px;font-weight:700;letter-spacing:0.8px;color:#E4E6DC;">ATC SCOPE // SECTOR IN-ES</span>
            <span style="font-family:'Space Mono';font-size:9px;color:#F5A623;">SWEEP 2.1S</span>
          </div>

          <!-- Radar Scope Well: 348x316 housing 272x272 scope cleanly with clear outer label margins -->
          <div style="position:relative;width:348px;height:316px;background:#0A0D0B;border:1px solid #263028;border-radius:4px;display:flex;justify-content:center;align-items:center;">
            <div style="width:272px;height:272px;">{radar_svg}</div>
            <!-- Cardinal Degree Readouts outside radar bezel -->
            <span style="position:absolute;top:6px;left:162px;font-family:'Space Mono';font-size:8px;font-weight:700;color:#F5A623;">000°</span>
            <span style="position:absolute;bottom:6px;left:162px;font-family:'Space Mono';font-size:8px;color:#9AA496;">180°</span>
            <span style="position:absolute;top:152px;left:9px;font-family:'Space Mono';font-size:8px;color:#9AA496;">270°</span>
            <span style="position:absolute;top:152px;right:8px;font-family:'Space Mono';font-size:8px;color:#9AA496;">090°</span>
            <!-- Outer Corner Telemetry -->
            <span style="position:absolute;top:8px;left:10px;font-family:'Space Mono';font-size:8px;color:#9AA496;">RNG 8200 KM</span>
            <span style="position:absolute;top:8px;right:10px;font-family:'Space Mono';font-size:8px;color:#F5A623;">TRK 218°</span>
            <span style="position:absolute;bottom:8px;left:10px;font-family:'Space Mono';font-size:8px;color:#8A9486;">MODE: STBY</span>
            <span style="position:absolute;bottom:8px;right:10px;font-family:'Space Mono';font-size:8px;color:#4BD17E;">IN-ES LINK</span>
            <!-- Target Callout: SPAIN-1 (ES) -->
            <div style="position:absolute;top:66px;left:156px;">
              {badge("SPAIN-1 (ES)", "#0D100E", "#F5A623", "#F5A623", "Space Mono", 8, 6, 2)}
            </div>
            <!-- Hub Callout: MAC-HUB (IN) -->
            <div style="position:absolute;top:226px;left:112px;">
              {badge("MAC-HUB (IN)", "#0D100E", "#4BD17E", "#4BD17E", "Space Mono", 8, 6, 2)}
            </div>
          </div>

          <!-- Radar Numeric Readout Strip -->
          <div style="width:348px;height:68px;background:#0A0D0B;border:1px solid #263028;border-radius:3px;display:flex;flex-direction:row;justify-content:space-between;align-items:center;padding:0 12px;box-sizing:border-box;">
            <div style="display:flex;flex-direction:column;gap:2px;width:98px;">
              <span style="font-family:'Space Mono';font-size:8px;letter-spacing:0.6px;color:#8A9486;">SQUAWK</span>
              <span style="font-family:'Monaspace Krypton';font-size:17px;font-weight:700;color:#F5A623;">7421</span>
              <span style="font-family:'IBM Plex Mono';font-size:8px;color:#8A9486;">ALT FL443</span>
            </div>
            <div style="width:1px;height:44px;background:#263028;"></div>
            <div style="display:flex;flex-direction:column;gap:2px;width:94px;">
              <span style="font-family:'Space Mono';font-size:8px;letter-spacing:0.6px;color:#8A9486;">RTT RING</span>
              <span style="font-family:'Monaspace Krypton';font-size:17px;font-weight:700;color:#E4E6DC;">214 MS</span>
              <span style="font-family:'IBM Plex Mono';font-size:8px;color:#4BD17E;">ROUTE OK</span>
            </div>
            <div style="width:1px;height:44px;background:#263028;"></div>
            <div style="display:flex;flex-direction:column;gap:2px;width:96px;">
              <span style="font-family:'Space Mono';font-size:8px;letter-spacing:0.6px;color:#8A9486;">AZIMUTH</span>
              <span style="font-family:'Monaspace Krypton';font-size:17px;font-weight:700;color:#E4E6DC;">218° SW</span>
              <span style="font-family:'IBM Plex Mono';font-size:8px;color:#8A9486;">GEO ARC</span>
            </div>
          </div>
        </div>

        <!-- RIGHT BAY: EURORACK PATCHBAY + CALLSIGN + GUARDED SWITCH -->
        <div style="display:flex;flex-direction:column;gap:10px;width:504px;height:444px;">

          <!-- Sub-panel 1: Modular Eurorack Patchbay -->
          <div style="position:relative;width:504px;height:230px;background:#171C18;border:1px solid #2D362F;border-radius:4px;display:flex;flex-direction:column;padding:10px 18px 10px 18px;gap:6px;box-sizing:border-box;">
            {corner_screws(6)}
            <div style="display:flex;flex-direction:row;justify-content:space-between;align-items:center;padding:0 6px;">
              <span style="font-family:'Space Grotesk';font-size:10px;font-weight:700;letter-spacing:0.8px;color:#E4E6DC;">MODULAR PATCHBAY // 3.5MM TRS</span>
              {badge("AUTO-PATCH [P]", "#0A0D0B", "#4A574B", "#F5A623", "Space Mono", 8, 7, 3)}
            </div>

            <!-- Patch Field with Jacks & Overlaid Jumper Cables -->
            <div style="position:relative;width:468px;height:164px;background:#0C0F0D;border:1px solid #252E27;border-radius:3px;display:flex;flex-direction:column;justify-content:space-between;padding:2px 12px;box-sizing:border-box;">
              {jack_row("NODE", "WIN11 LOCAL", "TAILSCALE", "MESH INGRESS", "#F5A623", "#F5A623", "#F5A623", "#F5A623")}
              {jack_row("WORK:\\", "SCOPED ROOT", "PORT 8765", "LOOPBACK ONLY", "#4BD17E", "#4BD17E", "#4BD17E", "#4BD17E")}
              {jack_row("POWER", "AC STAND-BY", "SLEEP-OFF", "KEEP AWAKE", "#C7C9B4", "#C7C9B4", "#4BD17E", "#4BD17E")}
              {jack_row("KEY", "64-HEX ACL", "DAEMON", "TASK SERVICE", "#B3842B", "#8C6726", "#F5A623", None)}
              <div style="position:absolute;top:0px;left:116px;width:232px;height:164px;">{patch_cables_svg()}</div>
            </div>

            <div style="display:flex;flex-direction:row;justify-content:space-between;align-items:center;padding:0 6px;">
              <span style="font-family:'IBM Plex Mono';font-size:8px;color:#4BD17E;">● 3/4 LINKS PATCHED</span>
              <span style="font-family:'IBM Plex Mono';font-size:8px;color:#F5A623;">○ PATCH KEY → DAEMON</span>
              <span style="font-family:'IBM Plex Mono';font-size:8px;color:#9AA496;">[W] SCOPE LOCK</span>
            </div>
          </div>

          <!-- Sub-panel 2: Callsign & Identity Strip -->
          <div style="position:relative;width:504px;height:78px;background:#171C18;border:1px solid #2D362F;border-radius:4px;display:flex;flex-direction:row;gap:12px;padding:12px 22px;align-items:center;box-sizing:border-box;">
            {corner_screws(6)}
            <div style="display:flex;flex-direction:column;gap:4px;width:204px;">
              <span style="font-family:'Space Mono';font-size:8px;letter-spacing:0.6px;color:#9AA496;">CALLSIGN / NODE ID [N]</span>
              <div style="height:30px;background:#0A0D0B;border:1px solid #F5A623;border-radius:2px;display:flex;flex-direction:row;align-items:center;justify-content:space-between;padding:0 10px;">
                <span style="font-family:'Monaspace Krypton';font-size:12px;font-weight:700;letter-spacing:0.8px;color:#E4E6DC;">SPAIN-1</span>
                <div style="width:6px;height:12px;background:#F5A623;"></div>
              </div>
            </div>
            <div style="display:flex;flex-direction:column;gap:4px;width:244px;">
              <span style="font-family:'Space Mono';font-size:8px;letter-spacing:0.6px;color:#9AA496;">TAILSCALE-USER-LOGIN ALLOWLIST</span>
              <div style="height:30px;background:#0A0D0B;border:1px solid #2D362F;border-radius:2px;display:flex;flex-direction:row;align-items:center;padding:0 10px;">
                <span style="font-family:'IBM Plex Mono';font-size:11px;color:#E4E6DC;">ops@antico.example</span>
              </div>
            </div>
          </div>

          <!-- Sub-panel 3: Guarded ARM & DEPLOY Switch -->
          <div style="position:relative;width:504px;height:116px;background:#171C18;border:1px solid #593C21;border-radius:4px;display:flex;flex-direction:row;justify-content:space-between;align-items:center;padding:12px 22px;box-sizing:border-box;">
            {corner_screws(6)}
            <div style="display:flex;flex-direction:column;gap:5px;width:246px;">
              <div style="display:flex;flex-direction:row;align-items:center;gap:6px;">
                <div style="width:7px;height:7px;background:#D93829;border-radius:1px;"></div>
                <span style="font-family:'Space Grotesk';font-size:11px;font-weight:700;letter-spacing:0.8px;color:#E4E6DC;">MASTER ARM // DEPLOY</span>
              </div>
              <span style="font-family:'IBM Plex Mono';font-size:9px;color:#9AA496;">GUARDED SAFETY SHROUD — DOWN</span>
              <div style="height:1px;width:230px;background:#2D362F;"></div>
              <div style="display:flex;flex-direction:row;gap:12px;">
                <span style="font-family:'Space Mono';font-size:9px;color:#F5A623;">[G] LIFT GUARD</span>
                <span style="font-family:'Space Mono';font-size:9px;color:#9AA496;">[F] THROW</span>
              </div>
              <span style="font-family:'IBM Plex Mono';font-size:8px;color:#F26B5E;">ADV: COMPLETE KEY PATCH FIRST</span>
            </div>

            <!-- Physical Red-Striped Guarded Switch -->
            <div style="position:relative;width:196px;height:92px;">
              {guarded_toggle_closed_svg()}
              <div style="position:absolute;top:25px;left:54px;width:88px;height:22px;display:flex;justify-content:center;align-items:center;">
                <span style="font-family:'Monaspace Krypton';font-size:8px;font-weight:700;letter-spacing:0.3px;color:#F5A623;">ARM &amp; DEPLOY</span>
              </div>
              <div style="position:absolute;bottom:6px;left:48px;width:100px;height:14px;display:flex;justify-content:center;align-items:center;">
                <span style="font-family:'Space Mono';font-size:7px;letter-spacing:0.8px;color:#9AA496;">SAFE / LOCKED</span>
              </div>
            </div>
          </div>

        </div>
      </div>

      <!-- Bottom Micro-Status Bar -->
      <div style="width:892px;height:28px;background:#121613;border:1px solid #252E27;border-radius:3px;display:flex;flex-direction:row;justify-content:space-between;align-items:center;padding:0 12px;box-sizing:border-box;">
        <span style="font-family:'Space Mono';font-size:8px;color:#9AA496;">BIN: ANTICO.EXE 6.02 MB // WIN11-X64 STATIC</span>
        <span style="font-family:'Space Mono';font-size:8px;color:#9AA496;">ACL: OWNER-ONLY</span>
        <span style="font-family:'Space Mono';font-size:8px;color:#9AA496;">PING: MUTE · AUDIO: OFF</span>
        <span style="font-family:'Space Mono';font-size:8px;color:#F5A623;">ANT-B01 · STBY</span>
      </div>
    </div>
    '''


def build_screen_02() -> str:
    radar_locked = load_radar_svg(locked=True, size=272)
    lamps = "".join([
        annunciator_lamp("PWR", "green", "AC-LOCK OK"),
        annunciator_lamp("MESH", "green", "TAILNET UP"),
        annunciator_lamp("ACL", "green", "ICACLS OK"),
        annunciator_lamp("TLS", "green", "SERVE :443"),
        annunciator_lamp("SVC", "green", "RUNNING"),
        annunciator_lamp("SYNC", "green", "200 · 14MS"),
    ])

    def copy_keycap(title: str, hotkey: str, primary: bool = False) -> str:
        bg = "#132E1E" if primary else "#1D231E"
        border = "#4BD17E" if primary else "#3D4A3F"
        fg = "#4BD17E" if primary else "#E4E6DC"
        pip = "#4BD17E" if primary else "#F5A623"
        return (
            f'<div style="width:107px;height:52px;background:{bg};border:1px solid {border};border-radius:3px;'
            'display:flex;flex-direction:column;justify-content:space-between;padding:7px 8px;box-sizing:border-box;">'
            f'<div style="display:flex;flex-direction:row;justify-content:space-between;align-items:center;">'
            f'<div style="width:12px;height:3px;background:{pip};border-radius:1px;"></div>'
            f'<span style="font-family:\'Space Mono\';font-size:7px;color:#9AA496;">{hotkey}</span>'
            '</div>'
            f'<span style="font-family:\'Space Grotesk\';font-size:9px;font-weight:700;letter-spacing:0.4px;color:{fg};">{title}</span>'
            '</div>'
        )

    return f'''
    <div id="Screen-02-Cleared-For-Ops" style="position:relative;width:920px;height:620px;background:#0D100E;border:1px solid #2E543D;border-radius:6px;display:flex;flex-direction:column;padding:12px 14px;gap:10px;box-sizing:border-box;overflow:hidden;">
      <!-- Top Avionics Bezel Bar -->
      <div style="position:relative;width:892px;height:44px;background:#171C18;border:1px solid #2E543D;border-radius:4px;display:flex;flex-direction:row;justify-content:space-between;align-items:center;padding:0 24px;box-sizing:border-box;">
        {corner_screws(6)}
        <div style="display:flex;flex-direction:row;align-items:center;gap:12px;">
          <div style="width:18px;height:18px;">{stencil_logo_svg("#4BD17E")}</div>
          <span style="font-family:'Monaspace Krypton';font-size:14px;font-weight:700;letter-spacing:0.6px;color:#E4E6DC;width:128px;">FLIGHT DECK</span>
          <div style="width:1px;height:16px;background:#2E543D;"></div>
          <span style="font-family:'Space Mono';font-size:10px;letter-spacing:0.4px;color:#9AA496;">B-02 // CLEARED FOR OPS</span>
        </div>
        <div style="display:flex;flex-direction:row;align-items:center;gap:8px;">
          <div style="background:#0A0D0B;border:1px solid #2E543D;border-radius:2px;padding:4px 8px;display:flex;flex-direction:row;align-items:center;gap:6px;">
            <span style="font-family:'Space Mono';font-size:9px;color:#8A9486;">SQK</span>
            <span style="font-family:'Monaspace Krypton';font-size:11px;font-weight:700;letter-spacing:0.6px;color:#4BD17E;">7421</span>
          </div>
          {badge("CLEARANCE GRANTED", "#11281B", "#4BD17E", "#4BD17E", "Space Mono", 9, 9, 4)}
        </div>
      </div>

      <!-- Annunciator Lamp Strip — ALL 6 LIT -->
      <div style="width:892px;height:54px;background:#171C18;border:1px solid #2E543D;border-radius:4px;display:flex;flex-direction:row;justify-content:space-between;align-items:center;padding:0 10px;gap:8px;box-sizing:border-box;">
        <div style="display:flex;flex-direction:row;align-items:center;gap:8px;">
          {lamps}
        </div>
        <div style="width:116px;height:40px;background:#11281B;border:1px solid #4BD17E;border-radius:3px;display:flex;flex-direction:column;justify-content:center;align-items:center;gap:2px;box-sizing:border-box;">
          <span style="font-family:'Space Grotesk';font-size:9px;font-weight:700;letter-spacing:0.8px;color:#4BD17E;">6 / 6 LIVE</span>
          <span style="font-family:'Space Mono';font-size:8px;color:#8EDBA9;">NOMINAL</span>
        </div>
      </div>

      <!-- Main Dual-Bay Instrument Deck -->
      <div style="display:flex;flex-direction:row;gap:12px;width:892px;height:444px;">

        <!-- LEFT BAY: LOCKED GREEN RADAR -->
        <div style="position:relative;width:376px;height:444px;background:#171C18;border:1px solid #2E543D;border-radius:4px;display:flex;flex-direction:column;padding:12px 14px;gap:10px;box-sizing:border-box;">
          {corner_screws(7)}
          <div style="display:flex;flex-direction:row;justify-content:space-between;align-items:center;padding:0 12px;">
            <span style="font-family:'Space Grotesk';font-size:10px;font-weight:700;letter-spacing:0.8px;color:#E4E6DC;">ATC SCOPE // LINK LOCKED</span>
            <span style="font-family:'Space Mono';font-size:9px;color:#4BD17E;">200 OK · 14MS</span>
          </div>

          <!-- Radar Scope Well -->
          <div style="position:relative;width:348px;height:316px;background:#09110C;border:1px solid #2E543D;border-radius:4px;display:flex;justify-content:center;align-items:center;">
            <div style="width:272px;height:272px;">{radar_locked}</div>
            <span style="position:absolute;top:6px;left:162px;font-family:'Space Mono';font-size:8px;font-weight:700;color:#4BD17E;">000°</span>
            <span style="position:absolute;bottom:6px;left:162px;font-family:'Space Mono';font-size:8px;color:#9AA496;">180°</span>
            <span style="position:absolute;top:152px;left:9px;font-family:'Space Mono';font-size:8px;color:#9AA496;">270°</span>
            <span style="position:absolute;top:152px;right:8px;font-family:'Space Mono';font-size:8px;color:#9AA496;">090°</span>
            <span style="position:absolute;top:8px;left:10px;font-family:'Space Mono';font-size:8px;color:#8EDBA9;">TLS / 443</span>
            <span style="position:absolute;top:8px;right:10px;font-family:'Space Mono';font-size:8px;color:#4BD17E;">LOCK 218°</span>
            <span style="position:absolute;bottom:8px;left:10px;font-family:'Space Mono';font-size:8px;color:#8EDBA9;">MODE: OPS</span>
            <span style="position:absolute;bottom:8px;right:10px;font-family:'Space Mono';font-size:8px;color:#4BD17E;">HTTP 200</span>
            <div style="position:absolute;top:66px;left:156px;">
              {badge("SPAIN-1 · LOCK", "#09110C", "#4BD17E", "#4BD17E", "Space Mono", 8, 6, 2)}
            </div>
            <div style="position:absolute;top:226px;left:112px;">
              {badge("MAC-HUB (IN)", "#09110C", "#4BD17E", "#4BD17E", "Space Mono", 8, 6, 2)}
            </div>
          </div>

          <!-- Radar Numeric Readout Strip -->
          <div style="width:348px;height:68px;background:#09110C;border:1px solid #2E543D;border-radius:3px;display:flex;flex-direction:row;justify-content:space-between;align-items:center;padding:0 12px;box-sizing:border-box;">
            <div style="display:flex;flex-direction:column;gap:2px;width:98px;">
              <span style="font-family:'Space Mono';font-size:8px;letter-spacing:0.6px;color:#8A9486;">STATUS</span>
              <span style="font-family:'Monaspace Krypton';font-size:17px;font-weight:700;color:#4BD17E;">LOCKED</span>
              <span style="font-family:'IBM Plex Mono';font-size:8px;color:#8EDBA9;">TLS VERIFIED</span>
            </div>
            <div style="width:1px;height:44px;background:#24402E;"></div>
            <div style="display:flex;flex-direction:column;gap:2px;width:94px;">
              <span style="font-family:'Space Mono';font-size:8px;letter-spacing:0.6px;color:#8A9486;">HEALTHZ</span>
              <span style="font-family:'Monaspace Krypton';font-size:17px;font-weight:700;color:#4BD17E;">14 MS</span>
              <span style="font-family:'IBM Plex Mono';font-size:8px;color:#8A9486;">200 OK</span>
            </div>
            <div style="width:1px;height:44px;background:#24402E;"></div>
            <div style="display:flex;flex-direction:column;gap:2px;width:96px;">
              <span style="font-family:'Space Mono';font-size:8px;letter-spacing:0.6px;color:#8A9486;">TOOLS</span>
              <span style="font-family:'Monaspace Krypton';font-size:17px;font-weight:700;color:#E4E6DC;">30 / 30</span>
              <span style="font-family:'IBM Plex Mono';font-size:8px;color:#8EDBA9;">ARMED</span>
            </div>
          </div>
        </div>

        <!-- RIGHT BAY: PAPER FLIGHT PROGRESS STRIP + COPY STRIP + ENGAGED SWITCH -->
        <div style="display:flex;flex-direction:column;gap:10px;width:504px;height:444px;">

          <!-- Sub-panel 1: Metal Holder clamping ICAO Paper Flight Progress Strip -->
          <div style="position:relative;width:504px;height:230px;background:#171C18;border:1px solid #2D362F;border-radius:4px;display:flex;flex-direction:column;padding:12px 22px;gap:8px;box-sizing:border-box;">
            {corner_screws(6)}
            <div style="display:flex;flex-direction:row;justify-content:space-between;align-items:center;">
              <span style="font-family:'Space Grotesk';font-size:10px;font-weight:700;letter-spacing:0.8px;color:#E4E6DC;">FLIGHT PROGRESS STRIP // BAY 01</span>
              <span style="font-family:'Space Mono';font-size:8px;color:#4BD17E;">VERIFIED · ACTIVE</span>
            </div>

            <!-- Paper Strip Stock (#E4E6DC off-white paper with crisp carbon ink!) -->
            <div style="width:460px;height:180px;background:#E4E6DC;border:2px solid #2C332D;border-radius:2px;display:flex;flex-direction:column;overflow:hidden;box-sizing:border-box;">
              <!-- Strip Header Band -->
              <div style="height:40px;background:#D6D9CE;border-bottom:1.5px solid #1C201D;display:flex;flex-direction:row;justify-content:space-between;align-items:center;padding:0 12px;box-sizing:border-box;">
                <div style="display:flex;flex-direction:row;align-items:center;gap:8px;">
                  <span style="font-family:'Monaspace Krypton';font-size:13px;font-weight:700;color:#111512;">DEP: MAC-HUB</span>
                  <div style="width:26px;height:10px;display:flex;align-items:center;">{arrow_svg("#155A32")}</div>
                  <span style="font-family:'Monaspace Krypton';font-size:13px;font-weight:700;color:#111512;">ARR: SPAIN-1</span>
                </div>
                {badge("CLEARED", "#D9EDE0", "#1E7A45", "#155A32", "Space Mono", 9, 8, 3)}
              </div>

              <!-- Row 1: ALT / FUEL / SQK -->
              <div style="height:42px;border-bottom:1px solid #8A9185;display:flex;flex-direction:row;box-sizing:border-box;">
                <div style="width:152px;border-right:1px solid #8A9185;padding:5px 10px;display:flex;flex-direction:column;justify-content:center;">
                  <span style="font-family:'Space Mono';font-size:7px;color:#3E453B;">ALTITUDE / TLS</span>
                  <span style="font-family:'Monaspace Krypton';font-size:13px;font-weight:700;color:#111512;">TLS/443</span>
                </div>
                <div style="width:152px;border-right:1px solid #8A9185;padding:5px 10px;display:flex;flex-direction:column;justify-content:center;">
                  <span style="font-family:'Space Mono';font-size:7px;color:#3E453B;">FUEL / POWER</span>
                  <span style="font-family:'Monaspace Krypton';font-size:13px;font-weight:700;color:#155A32;">AC-LOCK</span>
                </div>
                <div style="width:152px;padding:5px 10px;display:flex;flex-direction:column;justify-content:center;">
                  <span style="font-family:'Space Mono';font-size:7px;color:#3E453B;">TRANSPONDER</span>
                  <span style="font-family:'Monaspace Krypton';font-size:13px;font-weight:700;color:#111512;">SQK 7421</span>
                </div>
              </div>

              <!-- Row 2: KEY (masked token) -->
              <div style="height:48px;border-bottom:1px solid #8A9185;padding:5px 12px;display:flex;flex-direction:row;justify-content:space-between;align-items:center;box-sizing:border-box;">
                <div style="display:flex;flex-direction:column;gap:2px;">
                  <span style="font-family:'Space Mono';font-size:7px;color:#3E453B;">KEY (64-HEX BEARER · OWNER-ONLY ACL)</span>
                  <span style="font-family:'Monaspace Krypton';font-size:15px;font-weight:700;letter-spacing:1.2px;color:#111512;">9f4c••••a81e</span>
                </div>
                {badge("HOLD [R]: REVEAL", "#CFCFC3", "#5B6158", "#111512", "Space Mono", 8, 8, 4)}
              </div>

              <!-- Row 3: Route & Workspace -->
              <div style="height:46px;padding:4px 12px;display:flex;flex-direction:row;justify-content:space-between;align-items:center;background:#DCDFD5;box-sizing:border-box;">
                <div style="display:flex;flex-direction:column;gap:1px;">
                  <span style="font-family:'Space Mono';font-size:7px;color:#3E453B;">ENDPOINT</span>
                  <span style="font-family:'IBM Plex Mono';font-size:10px;font-weight:700;color:#111512;">https://spain-1.tailnet.ts.net/ui</span>
                </div>
                <div style="display:flex;flex-direction:column;align-items:flex-end;gap:1px;">
                  <span style="font-family:'Space Mono';font-size:7px;color:#3E453B;">WORKSPACE</span>
                  <span style="font-family:'IBM Plex Mono';font-size:10px;font-weight:700;color:#111512;">C:\\work · :8765</span>
                </div>
              </div>
            </div>
          </div>

          <!-- Sub-panel 2: Copy Action Strip -->
          <div style="position:relative;width:504px;height:96px;background:#171C18;border:1px solid #2D362F;border-radius:4px;display:flex;flex-direction:column;padding:10px 22px;gap:8px;box-sizing:border-box;">
            {corner_screws(6)}
            <div style="display:flex;flex-direction:row;justify-content:space-between;align-items:center;">
              <span style="font-family:'Space Grotesk';font-size:10px;font-weight:700;letter-spacing:0.8px;color:#E4E6DC;">DISPATCH // COPY STRIP</span>
              <span style="font-family:'IBM Plex Mono';font-size:8px;color:#9AA496;">ZERO-SECRET HTML · AUDIT ON</span>
            </div>
            <div style="display:flex;flex-direction:row;gap:10px;width:460px;">
              {copy_keycap("COPY TOKEN", "CTRL+1", False)}
              {copy_keycap("MCP JSON", "CTRL+2", False)}
              {copy_keycap("FLEET", "CTRL+3", False)}
              {copy_keycap("OPEN /UI", "CTRL+4", True)}
            </div>
          </div>

          <!-- Sub-panel 3: Engaged Guarded Switch & Checklist -->
          <div style="position:relative;width:504px;height:98px;background:#171C18;border:1px solid #2E543D;border-radius:4px;display:flex;flex-direction:row;justify-content:space-between;align-items:center;padding:10px 22px;box-sizing:border-box;">
            {corner_screws(6)}
            <div style="display:flex;flex-direction:row;align-items:center;gap:12px;">
              <div style="width:124px;height:74px;">{guarded_toggle_open_svg()}</div>
              <div style="display:flex;flex-direction:column;gap:4px;">
                <span style="font-family:'Space Grotesk';font-size:10px;font-weight:700;letter-spacing:0.8px;color:#4BD17E;">ENGAGED // OPS LIVE</span>
                <span style="font-family:'IBM Plex Mono';font-size:8.5px;color:#E4E6DC;">[OK] SHA-256 VERIFIED</span>
                <span style="font-family:'IBM Plex Mono';font-size:8.5px;color:#E4E6DC;">[OK] ICACLS OWNER ACL</span>
                <span style="font-family:'IBM Plex Mono';font-size:8.5px;color:#8EDBA9;">[OK] /HEALTHZ 200 · 14MS</span>
              </div>
            </div>
            <div style="width:98px;height:44px;background:#1F2520;border:1px solid #4A574B;border-radius:3px;display:flex;flex-direction:column;justify-content:center;align-items:center;gap:2px;">
              <span style="font-family:'Space Grotesk';font-size:9px;font-weight:700;letter-spacing:0.6px;color:#E4E6DC;">NEW NODE</span>
              <span style="font-family:'Space Mono';font-size:8px;color:#9AA496;">KEY [E]</span>
            </div>
          </div>

        </div>
      </div>

      <!-- Bottom Micro-Status Bar -->
      <div style="width:892px;height:28px;background:#101712;border:1px solid #24402E;border-radius:3px;display:flex;flex-direction:row;justify-content:space-between;align-items:center;padding:0 12px;box-sizing:border-box;">
        <span style="font-family:'Space Mono';font-size:8px;color:#8EDBA9;">DAEMON: ANTICODAEMON · UP (PID 4182)</span>
        <span style="font-family:'Space Mono';font-size:8px;color:#9AA496;">SERVE: HTTPS :443</span>
        <span style="font-family:'Space Mono';font-size:8px;color:#9AA496;">AUDIT: ~/.ANTICO/AUDIT.JSONL</span>
        <span style="font-family:'Space Mono';font-size:8px;color:#4BD17E;">ANT-B02 · CLEARED</span>
      </div>
    </div>
    '''


html = f'''<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8"/>
<title>Concept B — FLIGHT DECK</title>
</head>
<body style="margin:0;padding:0;background:#080A08;">
  <div id="Concept-B-Flight-Deck" style="width:1920px;height:700px;background:#080A08;display:flex;flex-direction:column;padding:16px 24px 24px 24px;gap:12px;box-sizing:border-box;">
    <!-- Subtle Showcase Board Header -->
    <div style="width:1872px;height:28px;display:flex;flex-direction:row;justify-content:space-between;align-items:center;padding:0 2px;box-sizing:border-box;">
      <div style="display:flex;flex-direction:row;align-items:center;gap:16px;">
        <span style="font-family:'Monaspace Krypton';font-size:12px;font-weight:700;letter-spacing:0.6px;color:#F5A623;width:236px;">CONCEPT B // FLIGHT DECK</span>
        <span style="font-family:'Space Mono';font-size:9px;letter-spacing:0.4px;color:#9AA496;">AVIONICS RADAR &amp; MODULAR EURORACK PATCHBAY</span>
      </div>
      <span style="font-family:'Space Mono';font-size:9px;letter-spacing:0.4px;color:#8A9486;">ANTICO-SETUP.EXE · B-01 / B-02</span>
    </div>

    <!-- Side-by-Side Showcase Pair -->
    <div style="display:flex;flex-direction:row;gap:32px;width:1872px;height:620px;">
      {build_screen_01()}
      {build_screen_02()}
    </div>
  </div>
</body>
</html>
'''

OUT_HTML.write_text(html, encoding="utf-8")
print(f"Wrote {OUT_HTML} ({len(html)} bytes)")
