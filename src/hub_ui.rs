//! Embedded zero-external-asset monochrome Hub & Menu-Bar Popover web UI.
//!
//! `GET /` serves strictly this static shell — no secrets, bearer values, or host
//! data are embedded in the HTML. All state and actions flow through same-origin
//! hub routes (`/api/fleet`, `/api/events`, `/api/nodes/...`, `/api/repair`,
//! `/api/check-all`, `/api/fleet/pair`).

/// Return the self-contained monochrome Hub & Popover HTML document.
pub fn hub_html() -> &'static str {
    HUB_HTML
}

const HUB_HTML: &str = r######"<!doctype html>
<html lang="en" data-theme="dark">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="referrer" content="no-referrer">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src 'self' data: blob:; connect-src 'self'; base-uri 'none'; form-action 'none';">
<title>antico hub</title>
<script>
(function(){
  try {
    var t = localStorage.getItem("antico_hub_theme");
    if (t === "light" || t === "dark") document.documentElement.setAttribute("data-theme", t);
  } catch (e) {}
  try {
    var q = new URLSearchParams(window.location.search);
    if (q.get("mode") === "popover") document.documentElement.classList.add("is-popover");
  } catch (e) {}
})();
</script>
<style>
  :root,
  html[data-theme="dark"] {
    --bg: #0A0A0A;
    --stage: #050505;
    --card: #141414;
    --chip: #1A1A1A;
    --hover: #1F1F1F;
    --ink: #FAFAFA;
    --ink-on-cta: #0A0A0A;
    --cta-hover: #E5E5E5;
    --muted: #A3A3A3;
    --subtle: #8A8A8A;
    --border: #262626;
    --border-strong: #3D3D3D;
    --shadow: 0 24px 64px rgba(0, 0, 0, 0.65);
    --shadow-sm: 0 1px 2px rgba(0, 0, 0, 0.50);
    --overlay: rgba(0, 0, 0, 0.72);
    --glass: rgba(10, 10, 10, 0.78);
  }

  html[data-theme="light"] {
    --bg: #FAFAFA;
    --stage: #141414;
    --card: #FFFFFF;
    --chip: #F4F4F4;
    --hover: #EEEEEE;
    --ink: #0A0A0A;
    --ink-on-cta: #FAFAFA;
    --cta-hover: #262626;
    --muted: #525252;
    --subtle: #666666;
    --border: #E5E5E5;
    --border-strong: #D4D4D4;
    --shadow: 0 24px 64px rgba(0, 0, 0, 0.12);
    --shadow-sm: 0 1px 2px rgba(0, 0, 0, 0.05);
    --overlay: rgba(10, 10, 10, 0.42);
    --glass: rgba(10, 10, 10, 0.72);
  }

  :root {
    --sans: "Geist", system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
    --mono: "Geist Mono", ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
    --ease: cubic-bezier(0.2, 0, 0, 1);
  }

  * { box-sizing: border-box; }
  html, body {
    margin: 0;
    padding: 0;
    height: 100%;
    background: var(--bg);
    color: var(--ink);
    font-family: var(--sans);
    font-size: 13px;
    line-height: 1.4;
    -webkit-font-smoothing: antialiased;
    text-rendering: optimizeLegibility;
  }

  ::selection {
    background: var(--ink);
    color: var(--ink-on-cta);
  }

  button, input, textarea, select {
    font: inherit;
    color: inherit;
  }

  button {
    cursor: pointer;
    background: none;
    border: none;
    padding: 0;
  }

  button:focus-visible,
  input:focus-visible,
  textarea:focus-visible,
  select:focus-visible {
    outline: 1.5px solid var(--ink);
    outline-offset: 2px;
  }

  .mono { font-family: var(--mono); }
  .tabnum { font-variant-numeric: tabular-nums; }
  .muted { color: var(--muted); }
  .subtle { color: var(--subtle); }
  .truncate {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .hidden { display: none !important; }

  /* Scrollbars */
  ::-webkit-scrollbar { width: 8px; height: 8px; }
  ::-webkit-scrollbar-track { background: transparent; }
  ::-webkit-scrollbar-thumb {
    background: var(--border-strong);
    border-radius: 999px;
    border: 2px solid transparent;
    background-clip: content-box;
  }
  ::-webkit-scrollbar-thumb:hover { background: var(--subtle); background-clip: content-box; }

  /* Icons */
  .ico {
    width: 15px;
    height: 15px;
    display: inline-block;
    flex-shrink: 0;
    vertical-align: middle;
  }
  .ico-sm { width: 13px; height: 13px; }
  .ico-lg { width: 20px; height: 20px; }

  /* Status dot */
  .dot {
    width: 7px;
    height: 7px;
    border-radius: 999px;
    background: var(--ink);
    display: inline-block;
    flex-shrink: 0;
  }
  .dot.off {
    background: transparent;
    border: 1.5px solid var(--subtle);
  }
  .dot.pulse {
    animation: pulse-mono 1.8s var(--ease) infinite;
  }
  @keyframes pulse-mono {
    0%, 100% { opacity: 1; }
    50% { opacity: 0.35; }
  }
  @keyframes spin-mono {
    to { transform: rotate(360deg); }
  }
  .spin { animation: spin-mono 0.9s linear infinite; }

  /* Shared buttons */
  .btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    height: 32px;
    padding: 0 12px;
    border-radius: 8px;
    font-size: 12.5px;
    font-weight: 500;
    letter-spacing: -0.01em;
    border: 1px solid var(--border);
    background: var(--card);
    color: var(--ink);
    white-space: nowrap;
    transition: background 140ms var(--ease), border-color 140ms var(--ease), opacity 140ms var(--ease);
  }
  .btn:hover:not(:disabled) {
    background: var(--hover);
    border-color: var(--border-strong);
  }
  .btn:disabled { opacity: 0.5; cursor: not-allowed; }
  .btn.primary {
    background: var(--ink);
    color: var(--ink-on-cta);
    border-color: var(--ink);
  }
  .btn.primary:hover:not(:disabled) {
    background: var(--cta-hover);
    border-color: var(--cta-hover);
  }
  .btn.ghost {
    background: transparent;
    border-color: transparent;
    color: var(--muted);
  }
  .btn.ghost:hover:not(:disabled) {
    background: var(--hover);
    color: var(--ink);
    border-color: transparent;
  }
  .btn.sm {
    height: 28px;
    padding: 0 10px;
    font-size: 12px;
    border-radius: 7px;
  }
  .btn.xs {
    height: 24px;
    padding: 0 8px;
    font-size: 12px;
    border-radius: 6px;
  }
  .btn.icon {
    width: 30px;
    padding: 0;
  }
  .btn.icon.sm {
    width: 26px;
    height: 26px;
  }
  .btn.full { width: 100%; }

  /* Brand mark */
  .brand {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    font-size: 14px;
    font-weight: 600;
    letter-spacing: -0.025em;
    color: var(--ink);
  }
  .brand-sub {
    font-weight: 400;
    color: var(--subtle);
    margin-left: -3px;
  }

  /* =========================================================
     FULL HUB SHELL
     ========================================================= */
  .hub-shell {
    display: flex;
    flex-direction: column;
    height: 100vh;
    width: 100%;
    overflow: hidden;
    background: var(--bg);
  }

  .titlebar {
    height: 52px;
    min-height: 52px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding: 0 16px;
    border-bottom: 1px solid var(--border);
    background: var(--bg);
    z-index: 20;
  }
  .tb-left { display: flex; align-items: center; gap: 12px; min-width: 0; }
  .tb-right { display: flex; align-items: center; gap: 8px; flex-shrink: 0; }

  .search-trigger {
    flex: 1;
    max-width: 420px;
    height: 32px;
    padding: 0 10px 0 12px;
    border-radius: 8px;
    background: var(--card);
    border: 1px solid var(--border);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    color: var(--subtle);
    font-size: 12.5px;
    transition: border-color 140ms var(--ease), background 140ms var(--ease);
  }
  .search-trigger:hover {
    border-color: var(--border-strong);
    background: var(--hover);
    color: var(--muted);
  }
  .search-trigger .left {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }
  .kbd {
    font-family: var(--mono);
    font-size: 11px;
    line-height: 1;
    padding: 3px 6px;
    border-radius: 5px;
    border: 1px solid var(--border);
    background: var(--chip);
    color: var(--muted);
    flex-shrink: 0;
  }

  .hub-body {
    flex: 1;
    min-height: 0;
    display: flex;
    overflow: hidden;
  }

  /* Sidebar */
  .sidebar {
    width: 224px;
    min-width: 224px;
    border-right: 1px solid var(--border);
    background: var(--bg);
    display: flex;
    flex-direction: column;
    padding: 14px 10px 12px;
    gap: 16px;
    overflow-y: auto;
  }
  .nav-group { display: flex; flex-direction: column; gap: 2px; }
  .nav-item {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    height: 32px;
    padding: 0 10px;
    border-radius: 8px;
    font-size: 13px;
    font-weight: 500;
    color: var(--muted);
    transition: background 120ms var(--ease), color 120ms var(--ease);
    text-align: left;
  }
  .nav-item:hover { background: var(--hover); color: var(--ink); }
  .nav-item.active { background: var(--chip); color: var(--ink); }
  .nav-item .left {
    display: flex;
    align-items: center;
    gap: 9px;
    min-width: 0;
  }
  .nav-count {
    font-family: var(--mono);
    font-size: 11px;
    min-width: 18px;
    height: 18px;
    padding: 0 5px;
    border-radius: 999px;
    background: var(--ink);
    color: var(--ink-on-cta);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    font-variant-numeric: tabular-nums;
  }
  .nav-label {
    font-size: 11.5px;
    font-weight: 500;
    color: var(--subtle);
    padding: 0 10px;
    margin-bottom: 4px;
  }
  .quick-item {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    height: 30px;
    padding: 0 10px;
    border-radius: 7px;
    font-size: 12.5px;
    color: var(--muted);
    transition: background 120ms var(--ease), color 120ms var(--ease);
  }
  .quick-item:hover { background: var(--hover); color: var(--ink); }
  .quick-item .left { display: flex; align-items: center; gap: 8px; min-width: 0; }
  .quick-item .ping { font-family: var(--mono); font-size: 11.5px; color: var(--subtle); font-variant-numeric: tabular-nums; }

  .sidebar-spacer { flex: 1; }

  .nearby-card {
    border: 1px dashed var(--border-strong);
    border-radius: 10px;
    padding: 12px;
    background: var(--bg);
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .nearby-card .t {
    font-size: 12.5px;
    font-weight: 500;
    color: var(--ink);
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .nearby-card .d {
    font-size: 12px;
    color: var(--subtle);
    line-height: 1.4;
  }

  /* Main pane */
  .main-pane {
    flex: 1;
    min-width: 0;
    overflow-y: auto;
    padding: 26px 28px 36px;
  }
  .main-inner {
    max-width: 1180px;
    margin: 0 auto;
    display: flex;
    flex-direction: column;
    gap: 24px;
  }

  .hero {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 16px;
    flex-wrap: wrap;
  }
  .hero h1 {
    margin: 0;
    font-size: 26px;
    font-weight: 600;
    letter-spacing: -0.035em;
    line-height: 1.15;
  }
  .hero p {
    margin: 6px 0 0;
    font-size: 13px;
    color: var(--muted);
  }
  .hero-actions { display: flex; align-items: center; gap: 8px; }

  /* Laptop cards grid */
  .fleet-grid {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 14px;
  }
  @media (max-width: 1120px) {
    .fleet-grid { grid-template-columns: repeat(2, minmax(0, 1fr)); }
  }
  @media (max-width: 760px) {
    .sidebar { display: none; }
    .fleet-grid { grid-template-columns: 1fr; }
    .main-pane { padding: 18px 16px 28px; }
  }

  .lcard {
    background: var(--card);
    border: 1px solid var(--border);
    border-radius: 12px;
    padding: 12px;
    display: flex;
    flex-direction: column;
    gap: 11px;
    transition: border-color 140ms var(--ease);
  }
  .lcard:hover { border-color: var(--border-strong); }
  .lcard.asleep {
    background: var(--bg);
    border-style: dashed;
    border-color: var(--border-strong);
  }

  .peek-frame {
    position: relative;
    width: 100%;
    aspect-ratio: 16 / 10;
    border-radius: 8px;
    overflow: hidden;
    background: var(--stage);
    border: 1px solid var(--border);
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
  }
  .peek-frame img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
    transition: transform 220ms var(--ease);
  }
  .peek-frame:hover img { transform: scale(1.015); }
  .peek-badge {
    position: absolute;
    top: 8px;
    right: 8px;
    font-family: var(--mono);
    font-size: 11px;
    line-height: 1;
    padding: 4px 7px;
    border-radius: 999px;
    background: var(--glass);
    color: #FAFAFA;
    border: 1px solid rgba(255, 255, 255, 0.14);
    font-variant-numeric: tabular-nums;
  }
  .peek-placeholder {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 6px;
    color: #8A8A8A;
    font-size: 12px;
    padding: 12px;
    text-align: center;
  }
  .peek-frame.asleep-box {
    background: var(--card);
    border-style: solid;
    border-color: var(--border);
    cursor: default;
  }
  .peek-frame.asleep-box .peek-placeholder { color: var(--subtle); }

  .lcard-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  .lcard-name {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 14px;
    font-weight: 600;
    letter-spacing: -0.015em;
    min-width: 0;
  }
  .lcard-ping {
    font-family: var(--mono);
    font-size: 12px;
    color: var(--muted);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .meter-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    font-size: 12px;
    color: var(--subtle);
  }
  .meter-vals {
    font-family: var(--mono);
    color: var(--muted);
    font-variant-numeric: tabular-nums;
  }
  .bar-track {
    width: 100%;
    height: 3px;
    border-radius: 999px;
    background: var(--chip);
    overflow: hidden;
  }
  .bar-fill {
    height: 100%;
    border-radius: 999px;
    background: var(--ink);
    transition: width 240ms var(--ease);
  }
  .lcard-status {
    font-size: 12px;
    color: var(--muted);
    min-height: 17px;
  }
  .lcard-actions {
    display: flex;
    gap: 6px;
    margin-top: 2px;
  }
  .lcard-actions .btn.main { flex: 1; }

  .empty-card {
    background: var(--card);
    border: 1px dashed var(--border-strong);
    border-radius: 12px;
    padding: 36px 24px;
    text-align: center;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    grid-column: 1 / -1;
  }
  .empty-card h3 { margin: 0; font-size: 16px; font-weight: 600; letter-spacing: -0.02em; }
  .empty-card p { margin: 0; font-size: 13px; color: var(--muted); max-width: 360px; }

  /* Recent moves panel */
  .section-card {
    background: var(--card);
    border: 1px solid var(--border);
    border-radius: 12px;
    overflow: hidden;
  }
  .section-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 13px 16px;
    border-bottom: 1px solid var(--border);
    flex-wrap: wrap;
  }
  .section-title {
    display: flex;
    align-items: baseline;
    gap: 10px;
    min-width: 0;
  }
  .section-title h2 {
    margin: 0;
    font-size: 14px;
    font-weight: 600;
    letter-spacing: -0.015em;
  }
  .section-title span {
    font-size: 12px;
    color: var(--subtle);
  }

  .seg {
    display: inline-flex;
    align-items: center;
    padding: 2px;
    border-radius: 8px;
    background: var(--bg);
    border: 1px solid var(--border);
    gap: 2px;
  }
  .seg button {
    height: 24px;
    padding: 0 10px;
    border-radius: 6px;
    font-size: 12px;
    font-weight: 500;
    color: var(--muted);
    transition: background 120ms var(--ease), color 120ms var(--ease);
    white-space: nowrap;
  }
  .seg button:hover { color: var(--ink); }
  .seg button.active {
    background: var(--ink);
    color: var(--ink-on-cta);
  }

  .moves-list { display: flex; flex-direction: column; }
  .move-row {
    display: grid;
    grid-template-columns: 20px 104px minmax(0, 1fr) auto auto;
    align-items: center;
    gap: 12px;
    padding: 10px 16px;
    border-bottom: 1px solid var(--border);
    font-size: 12.5px;
    transition: background 120ms var(--ease);
  }
  .move-row:last-child { border-bottom: none; }
  .move-row:hover { background: var(--hover); }
  .move-host {
    font-family: var(--mono);
    font-size: 12px;
    color: var(--muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .move-desc {
    color: var(--ink);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .move-meta {
    font-family: var(--mono);
    font-size: 12px;
    color: var(--subtle);
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }
  .moves-empty {
    padding: 24px 16px;
    text-align: center;
    color: var(--subtle);
    font-size: 12.5px;
  }
  @media (max-width: 720px) {
    .move-row {
      grid-template-columns: 18px minmax(0, 1fr) auto;
      gap: 8px;
    }
    .move-host, .move-meta { display: none; }
  }

  /* Laptops table view */
  .inv-table { width: 100%; border-collapse: collapse; }
  .inv-table th {
    text-align: left;
    font-size: 11.5px;
    font-weight: 500;
    color: var(--subtle);
    padding: 10px 16px;
    border-bottom: 1px solid var(--border);
  }
  .inv-table td {
    padding: 12px 16px;
    border-bottom: 1px solid var(--border);
    font-size: 13px;
    vertical-align: middle;
  }
  .inv-table tr:last-child td { border-bottom: none; }
  .inv-table tr:hover td { background: var(--hover); }

  /* =========================================================
     LIVE SCREEN VIEW
     ========================================================= */
  .live-shell {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    background: var(--bg);
  }
  .live-topbar {
    height: 52px;
    min-height: 52px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 0 14px;
    border-bottom: 1px solid var(--border);
    background: var(--bg);
  }
  .live-tl {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
  }
  .live-title {
    font-size: 13.5px;
    font-weight: 600;
    letter-spacing: -0.015em;
    display: flex;
    align-items: center;
    gap: 7px;
  }
  .live-meta {
    font-family: var(--mono);
    font-size: 12px;
    color: var(--subtle);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .live-tr { display: flex; align-items: center; gap: 6px; flex-shrink: 0; }

  .mode-seg {
    display: inline-flex;
    align-items: center;
    padding: 3px;
    border-radius: 9px;
    background: var(--card);
    border: 1px solid var(--border-strong);
    gap: 2px;
  }
  .mode-seg button {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 26px;
    padding: 0 12px;
    border-radius: 6px;
    font-size: 12px;
    font-weight: 500;
    color: var(--muted);
    transition: background 140ms var(--ease), color 140ms var(--ease);
  }
  .mode-seg button:hover { color: var(--ink); }
  .mode-seg button.active {
    background: var(--ink);
    color: var(--ink-on-cta);
  }

  .live-body {
    flex: 1;
    min-height: 0;
    display: flex;
    overflow: hidden;
  }
  .stage-col {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    background: var(--stage);
    position: relative;
  }
  .stage-top-hint {
    position: absolute;
    top: 12px;
    left: 14px;
    right: 14px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    pointer-events: none;
    z-index: 4;
  }
  .stage-pill {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    padding: 5px 10px;
    border-radius: 999px;
    background: var(--glass);
    color: #FAFAFA;
    border: 1px solid rgba(255, 255, 255, 0.14);
    font-family: var(--mono);
    font-size: 11px;
    letter-spacing: 0.02em;
  }
  .stage-pill .dot { background: #FAFAFA; }
  .stage-note {
    font-size: 11.5px;
    color: #A3A3A3;
    background: var(--glass);
    padding: 4px 9px;
    border-radius: 999px;
    border: 1px solid rgba(255, 255, 255, 0.10);
  }

  .stage-canvas {
    flex: 1;
    min-height: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    position: relative;
    overflow: hidden;
    outline: none;
    user-select: none;
  }
  .stage-canvas.controlling { cursor: crosshair; }
  .stage-canvas.dragover::after {
    content: "Drop file to send it to this laptop";
    position: absolute;
    inset: 14px;
    border: 1.5px dashed #FAFAFA;
    border-radius: 12px;
    background: rgba(10, 10, 10, 0.78);
    color: #FAFAFA;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 14px;
    font-weight: 500;
    z-index: 8;
  }
  .stage-canvas img {
    max-width: 100%;
    max-height: 100%;
    width: 100%;
    height: 100%;
    object-fit: contain;
    display: block;
    -webkit-user-drag: none;
  }
  .stage-empty {
    position: absolute;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    color: #A3A3A3;
    font-size: 13px;
    text-align: center;
    padding: 20px;
  }

  .stage-bottom {
    height: 40px;
    min-height: 40px;
    padding: 0 12px;
    border-top: 1px solid #262626;
    background: #0A0A0A;
    color: #FAFAFA;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }
  .stage-bottom .left { display: flex; align-items: center; gap: 6px; min-width: 0; }
  .stage-bottom .right {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 12px;
    color: #8A8A8A;
    white-space: nowrap;
  }
  .sb-btn {
    height: 26px;
    padding: 0 9px;
    border-radius: 6px;
    font-size: 12px;
    font-weight: 500;
    color: #FAFAFA;
    background: #141414;
    border: 1px solid #262626;
    display: inline-flex;
    align-items: center;
    gap: 5px;
    transition: background 120ms var(--ease), border-color 120ms var(--ease);
  }
  .sb-btn:hover { background: #1F1F1F; border-color: #3D3D3D; }
  .sb-select {
    height: 26px;
    padding: 0 8px;
    border-radius: 6px;
    font-size: 12px;
    color: #FAFAFA;
    background: #141414;
    border: 1px solid #262626;
  }

  /* Inspector (304px) */
  .inspector {
    width: 304px;
    min-width: 304px;
    border-left: 1px solid var(--border);
    background: var(--bg);
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }
  @media (max-width: 900px) {
    .inspector { width: 260px; min-width: 260px; }
  }
  .insp-tabs {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    border-bottom: 1px solid var(--border);
    height: 40px;
    min-height: 40px;
  }
  .insp-tabs button {
    font-size: 12px;
    font-weight: 500;
    color: var(--subtle);
    border-bottom: 2px solid transparent;
    transition: color 120ms var(--ease), border-color 120ms var(--ease);
  }
  .insp-tabs button:hover { color: var(--ink); }
  .insp-tabs button.active {
    color: var(--ink);
    border-bottom-color: var(--ink);
  }
  .insp-scroll {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 14px;
    display: flex;
    flex-direction: column;
    gap: 16px;
  }
  .insp-section-title {
    font-size: 12px;
    font-weight: 500;
    color: var(--subtle);
    margin: 0 0 8px;
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  .job-card {
    background: var(--card);
    border: 1px solid var(--border);
    border-radius: 10px;
    padding: 11px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .job-card .top {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 8px;
  }
  .job-card .name { font-size: 12.5px; font-weight: 600; color: var(--ink); word-break: break-word; }
  .job-card .sub { font-family: var(--mono); font-size: 11.5px; color: var(--subtle); }
  .job-card .btns { display: flex; gap: 6px; }
  .job-card .btns .btn { flex: 1; }

  .kv-list {
    background: var(--card);
    border: 1px solid var(--border);
    border-radius: 10px;
    overflow: hidden;
  }
  .kv-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 8px 11px;
    border-bottom: 1px solid var(--border);
    font-size: 12.5px;
  }
  .kv-row:last-child { border-bottom: none; }
  .kv-row .k { color: var(--muted); }
  .kv-row .v { font-family: var(--mono); font-size: 12px; color: var(--ink); font-variant-numeric: tabular-nums; }

  .safe-card {
    border: 1px solid var(--border);
    border-radius: 10px;
    padding: 11px;
    background: var(--card);
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .safe-card .t {
    font-size: 12.5px;
    font-weight: 500;
    color: var(--ink);
    display: flex;
    align-items: center;
    gap: 7px;
  }
  .safe-card .d { font-size: 12px; color: var(--subtle); line-height: 1.4; }

  .insp-cmd {
    padding: 10px 12px;
    border-top: 1px solid var(--border);
    display: flex;
    align-items: center;
    gap: 6px;
    background: var(--bg);
  }
  .insp-cmd input {
    flex: 1;
    min-width: 0;
    height: 30px;
    padding: 0 9px;
    border-radius: 7px;
    border: 1px solid var(--border);
    background: var(--card);
    font-family: var(--mono);
    font-size: 12px;
    color: var(--ink);
  }
  .insp-cmd input::placeholder { color: var(--subtle); font-family: var(--sans); }

  /* Inspector Shell output */
  .term-log {
    background: var(--stage);
    border: 1px solid var(--border);
    border-radius: 9px;
    padding: 10px;
    font-family: var(--mono);
    font-size: 11.5px;
    line-height: 1.5;
    color: #FAFAFA;
    white-space: pre-wrap;
    word-break: break-word;
    max-height: 340px;
    overflow-y: auto;
  }
  .chip-row { display: flex; flex-wrap: wrap; gap: 5px; }
  .chip-btn {
    height: 24px;
    padding: 0 8px;
    border-radius: 6px;
    background: var(--chip);
    border: 1px solid var(--border);
    font-family: var(--mono);
    font-size: 11px;
    color: var(--muted);
  }
  .chip-btn:hover { color: var(--ink); border-color: var(--border-strong); }

  /* Inspector Files / Apps rows */
  .mini-list { display: flex; flex-direction: column; gap: 4px; }
  .mini-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 7px 9px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: var(--card);
    font-size: 12px;
  }
  .mini-row.clickable { cursor: pointer; }
  .mini-row.clickable:hover { background: var(--hover); border-color: var(--border-strong); }
  .mini-row .l {
    display: flex;
    align-items: center;
    gap: 7px;
    min-width: 0;
  }
  .mini-row .r { display: flex; align-items: center; gap: 4px; flex-shrink: 0; }
  .path-bar {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-bottom: 8px;
  }
  .path-bar input {
    flex: 1;
    min-width: 0;
    height: 28px;
    padding: 0 8px;
    border-radius: 7px;
    border: 1px solid var(--border);
    background: var(--card);
    font-family: var(--mono);
    font-size: 11.5px;
  }

  /* =========================================================
     COMPACT MENU-BAR POPOVER MODE (?mode=popover)
     ========================================================= */
  .popover-shell { display: none; }
  html.is-popover .hub-shell { display: none; }
  html.is-popover body {
    background: var(--bg);
    overflow: hidden;
  }
  html.is-popover .popover-shell {
    display: flex;
    flex-direction: column;
    height: 100vh;
    width: 100%;
    max-width: 420px;
    margin: 0 auto;
    background: var(--bg);
    overflow: hidden;
  }
  .pop-head {
    height: 48px;
    min-height: 48px;
    padding: 0 14px;
    border-bottom: 1px solid var(--border);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  .pop-status {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 12px;
    color: var(--muted);
    margin-left: 4px;
  }
  .pop-scroll {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 12px 14px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .pop-sec-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: 12px;
    color: var(--subtle);
    margin-bottom: 8px;
  }
  .pop-sec-head b { font-weight: 500; color: var(--muted); }
  .pop-list { display: flex; flex-direction: column; gap: 8px; }
  .pop-card {
    background: var(--card);
    border: 1px solid var(--border);
    border-radius: 10px;
    padding: 11px;
    display: flex;
    flex-direction: column;
    gap: 9px;
  }
  .pop-card.asleep {
    background: var(--bg);
    border-style: dashed;
    border-color: var(--border-strong);
  }
  .pop-card.nearby {
    background: var(--bg);
    border-style: dashed;
    border-color: var(--border-strong);
    flex-direction: row;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }
  .pop-card .row-top {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 8px;
  }
  .pop-card .nm {
    font-size: 13.5px;
    font-weight: 600;
    letter-spacing: -0.015em;
    display: flex;
    align-items: center;
    gap: 7px;
  }
  .pop-card .meta {
    font-size: 12px;
    color: var(--subtle);
    margin-top: 2px;
  }
  .pop-card .pct {
    font-family: var(--mono);
    font-size: 12px;
    color: var(--muted);
    font-variant-numeric: tabular-nums;
  }
  .pop-card .btns { display: flex; gap: 6px; }
  .pop-card .btns .main { flex: 1; }
  .pop-job {
    background: var(--card);
    border: 1px solid var(--border);
    border-radius: 10px;
    padding: 10px 11px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }
  .pop-job .t { font-size: 12.5px; font-weight: 500; color: var(--ink); }
  .pop-job .s { font-size: 11.5px; color: var(--subtle); margin-top: 1px; }
  .pop-foot {
    height: 44px;
    min-height: 44px;
    padding: 0 14px;
    border-top: 1px solid var(--border);
    display: flex;
    align-items: center;
    justify-content: space-between;
    background: var(--bg);
  }
  .pop-link {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 12.5px;
    font-weight: 500;
    color: var(--muted);
    padding: 5px 7px;
    border-radius: 7px;
    transition: background 120ms var(--ease), color 120ms var(--ease);
  }
  .pop-link:hover { background: var(--hover); color: var(--ink); }

  /* =========================================================
     MODALS & COMMAND PALETTE
     ========================================================= */
  .modal-backdrop {
    position: fixed;
    inset: 0;
    background: var(--overlay);
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 18px;
    z-index: 100;
  }
  .modal {
    width: 100%;
    max-width: 440px;
    background: var(--card);
    border: 1px solid var(--border-strong);
    border-radius: 14px;
    box-shadow: var(--shadow);
    overflow: hidden;
    display: flex;
    flex-direction: column;
  }
  .modal.wide { max-width: 680px; }
  .modal-head {
    padding: 14px 16px;
    border-bottom: 1px solid var(--border);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }
  .modal-head h3 {
    margin: 0;
    font-size: 14.5px;
    font-weight: 600;
    letter-spacing: -0.02em;
  }
  .modal-body {
    padding: 18px 18px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .modal-foot {
    padding: 12px 16px;
    border-top: 1px solid var(--border);
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 8px;
  }
  .field { display: flex; flex-direction: column; gap: 6px; }
  .field label { font-size: 12.5px; font-weight: 500; color: var(--ink); }
  .field input, .field textarea {
    width: 100%;
    height: 36px;
    padding: 0 11px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: var(--bg);
    font-size: 13px;
    color: var(--ink);
  }
  .field textarea { height: 96px; padding: 9px 11px; resize: vertical; font-family: var(--mono); font-size: 12px; }
  .field input:focus, .field textarea:focus { border-color: var(--ink); outline: none; }
  .field .hint { font-size: 11.5px; color: var(--subtle); }
  .form-err {
    padding: 9px 11px;
    border-radius: 8px;
    border: 1px solid var(--ink);
    background: var(--bg);
    font-size: 12.5px;
    color: var(--ink);
  }

  /* Repair modal center */
  .repair-hero {
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    gap: 8px;
    padding: 6px 0 4px;
  }
  .repair-hero h4 {
    margin: 6px 0 0;
    font-size: 20px;
    font-weight: 600;
    letter-spacing: -0.03em;
  }
  .repair-hero p { margin: 0; font-size: 13px; color: var(--muted); }
  .stage-list { display: flex; flex-direction: column; gap: 8px; margin-top: 6px; }
  .stage-item {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 10px;
    padding: 9px 11px;
    border-radius: 9px;
    background: var(--bg);
    border: 1px solid var(--border);
  }
  .stage-item .left { display: flex; align-items: flex-start; gap: 9px; min-width: 0; }
  .stage-item .lbl { font-size: 13px; font-weight: 500; color: var(--ink); }
  .stage-item .det { font-size: 11.5px; color: var(--subtle); margin-top: 2px; word-break: break-word; }
  .stage-item .st { font-family: var(--mono); font-size: 11.5px; color: var(--subtle); flex-shrink: 0; }

  /* Command palette */
  .cmdk-box {
    width: 100%;
    max-width: 520px;
    background: var(--card);
    border: 1px solid var(--border-strong);
    border-radius: 14px;
    box-shadow: var(--shadow);
    overflow: hidden;
    align-self: flex-start;
    margin-top: 12vh;
  }
  .cmdk-input-wrap {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 12px 14px;
    border-bottom: 1px solid var(--border);
  }
  .cmdk-input-wrap input {
    flex: 1;
    border: none;
    background: transparent;
    font-size: 14px;
    color: var(--ink);
    outline: none;
  }
  .cmdk-list {
    max-height: 320px;
    overflow-y: auto;
    padding: 6px;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .cmdk-item {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 9px 10px;
    border-radius: 8px;
    font-size: 13px;
    color: var(--muted);
    text-align: left;
  }
  .cmdk-item .left { display: flex; align-items: center; gap: 9px; min-width: 0; }
  .cmdk-item.active,
  .cmdk-item:hover {
    background: var(--hover);
    color: var(--ink);
  }
  .cmdk-item .tag { font-family: var(--mono); font-size: 11px; color: var(--subtle); }

  /* Toast */
  .toast {
    position: fixed;
    left: 50%;
    bottom: 20px;
    transform: translateX(-50%);
    background: var(--ink);
    color: var(--ink-on-cta);
    padding: 8px 14px;
    border-radius: 999px;
    font-size: 12.5px;
    font-weight: 500;
    box-shadow: var(--shadow-sm);
    z-index: 200;
    pointer-events: none;
    transition: opacity 160ms var(--ease);
  }
  .toast.hidden { opacity: 0; }
</style>
</head>
<body>

<!-- =========================================================
     COMPACT MENU-BAR POPOVER (?mode=popover)
     ========================================================= -->
<div class="popover-shell" id="popover-shell">
  <header class="pop-head">
    <div style="display:flex;align-items:center;gap:6px;min-width:0;">
      <span class="brand" id="pop-brand"></span>
      <span class="pop-status"><span class="dot" id="pop-dot"></span><span id="pop-status-text">Checking…</span></span>
    </div>
    <div style="display:flex;align-items:center;gap:4px;">
      <button class="btn ghost icon sm" id="pop-theme-btn" title="Switch theme" aria-label="Switch theme"></button>
      <button class="btn ghost icon sm" id="pop-expand-btn" title="Open full hub" aria-label="Open full hub"></button>
    </div>
  </header>

  <div class="pop-scroll">
    <section>
      <div class="pop-sec-head">
        <b>Your laptops</b>
        <span class="tabnum" id="pop-counts">0 linked</span>
      </div>
      <div class="pop-list" id="pop-laptops"></div>
    </section>

    <div id="pop-nearby"></div>

    <section>
      <div class="pop-sec-head">
        <b>Doing stuff right now</b>
        <span class="tabnum" id="pop-jobs-count">0 running</span>
      </div>
      <div class="pop-list" id="pop-jobs"></div>
    </section>
  </div>

  <footer class="pop-foot">
    <button class="pop-link" id="pop-repair-btn"></button>
    <button class="pop-link" id="pop-open-hub-btn"></button>
  </footer>
</div>

<!-- =========================================================
     FULL HUB DESKTOP WINDOW
     ========================================================= -->
<div class="hub-shell" id="hub-shell">
  <header class="titlebar" id="main-titlebar">
    <div class="tb-left">
      <button class="brand" id="hub-home-btn" aria-label="Go to overview"></button>
    </div>
    <button class="search-trigger" id="cmdk-trigger" type="button" aria-label="Open quick jump">
      <span class="left" id="cmdk-trigger-inner"></span>
      <span class="kbd">⌘K</span>
    </button>
    <div class="tb-right">
      <button class="btn sm" id="hub-repair-btn"></button>
      <button class="btn ghost icon sm" id="hub-theme-btn" title="Switch theme" aria-label="Switch theme"></button>
    </div>
  </header>

  <div class="hub-body" id="hub-browse-body">
    <aside class="sidebar">
      <nav class="nav-group" id="sidebar-nav" aria-label="Main"></nav>
      <div>
        <div class="nav-label">Quick jump</div>
        <div class="nav-group" id="sidebar-quick"></div>
      </div>
      <div class="sidebar-spacer"></div>
      <div id="sidebar-nearby"></div>
    </aside>

    <main class="main-pane">
      <div class="main-inner" id="main-view"></div>
    </main>
  </div>

  <!-- Live Screen View -->
  <div class="live-shell hidden" id="live-shell">
    <header class="live-topbar">
      <div class="live-tl">
        <button class="btn ghost icon sm" id="live-back-btn" title="Back to overview" aria-label="Back to overview"></button>
        <div class="live-title">
          <span class="dot" id="live-dot"></span>
          <span id="live-name">laptop</span>
        </div>
        <span class="live-meta" id="live-meta"></span>
      </div>

      <div class="mode-seg" role="group" aria-label="Screen mode">
        <button id="mode-watch-btn" class="active" type="button"></button>
        <button id="mode-ctrl-btn" type="button"></button>
      </div>

      <div class="live-tr">
        <button class="btn sm" id="live-snap-btn" type="button"></button>
        <button class="btn ghost icon sm" id="live-theme-btn" title="Switch theme" aria-label="Switch theme"></button>
        <button class="btn ghost icon sm" id="live-expand-btn" title="Toggle full screen" aria-label="Toggle full screen"></button>
      </div>
    </header>

    <div class="live-body">
      <div class="stage-col">
        <div class="stage-top-hint">
          <span class="stage-pill"><span class="dot pulse"></span><span id="stage-pill-text">LIVE · WATCHING SAFE</span></span>
          <span class="stage-note" id="stage-drop-note">Drop a file here to send</span>
        </div>

        <div class="stage-canvas" id="stage-canvas" tabindex="0" aria-label="Live laptop screen">
          <img id="live-stream-img" alt="Live screen preview" draggable="false" />
          <div class="stage-empty hidden" id="stage-empty">
            <span id="stage-empty-text">Connecting to screen…</span>
            <button class="btn sm" id="stage-retry-btn" type="button">Try again</button>
          </div>
        </div>

        <div class="stage-bottom">
          <div class="left">
            <select class="sb-select" id="display-picker" aria-label="Choose display">
              <option value="0">Display 1</option>
            </select>
            <button class="sb-btn" id="paste-text-btn" type="button"></button>
            <button class="sb-btn" id="alt-tab-btn" type="button">Alt+Tab</button>
          </div>
          <div class="right" id="stage-lock-hint">Clicks are locked until Take control</div>
        </div>
      </div>

      <aside class="inspector">
        <div class="insp-tabs" id="insp-tabs" role="tablist">
          <button data-tab="now" class="active" role="tab">Now</button>
          <button data-tab="shell" role="tab">Shell</button>
          <button data-tab="files" role="tab">Files</button>
          <button data-tab="apps" role="tab">Apps</button>
        </div>
        <div class="insp-scroll" id="insp-body"></div>
        <form class="insp-cmd" id="quick-cmd-form">
          <input id="quick-cmd-input" type="text" placeholder="Run a quick command…" autocomplete="off" spellcheck="false" />
          <button class="btn primary xs" type="submit">Run</button>
        </form>
      </aside>
    </div>
  </div>
</div>

<!-- =========================================================
     MODALS
     ========================================================= -->
<div class="modal-backdrop hidden" id="modal-root" role="dialog" aria-modal="true"></div>
<div class="toast hidden" id="toast" role="status" aria-live="polite"></div>

<script>
(function(){
  "use strict";

  /* -------------------------------------------------------
     SVG ICONS (1.5px stroke, strictly monochrome currentColor)
     ------------------------------------------------------- */
  function brandMark(size) {
    var s = size || 18;
    return '<svg width="' + s + '" height="' + s + '" viewBox="0 0 64 64" fill="none" aria-hidden="true">' +
      '<circle cx="24" cy="32" r="14" stroke="currentColor" stroke-width="3.2"/>' +
      '<circle cx="40" cy="32" r="14" stroke="currentColor" stroke-width="3.2"/>' +
      '<line x1="25" y1="32" x2="39" y2="32" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"/>' +
      '<circle cx="24" cy="32" r="3.2" fill="currentColor"/>' +
      '<circle cx="40" cy="32" r="3.2" fill="currentColor"/>' +
      '</svg>';
  }

  var ICONS = {
    sun: '<svg class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.41 1.41"/></svg>',
    moon: '<svg class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12.79A9 9 0 1 1 11.21 3a7 7 0 0 0 9.79 9.79z"/></svg>',
    grid: '<svg class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="7" height="7" rx="1.5"/><rect x="14" y="3" width="7" height="7" rx="1.5"/><rect x="3" y="14" width="7" height="7" rx="1.5"/><rect x="14" y="14" width="7" height="7" rx="1.5"/></svg>',
    monitor: '<svg class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="3" width="20" height="14" rx="2"/><path d="M8 21h8M12 17v4"/></svg>',
    activity: '<svg class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M3 12h4l3-7 4 14 3-7h4"/></svg>',
    laptop: '<svg class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><rect x="4" y="5" width="16" height="11" rx="1.5"/><path d="M2 19h20"/></svg>',
    terminal: '<svg class="ico ico-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M5 7l5 5-5 5M12 17h7"/></svg>',
    search: '<svg class="ico ico-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="7"/><path d="M20 20l-3.5-3.5"/></svg>',
    refresh: '<svg class="ico ico-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12a9 9 0 1 1-9-9c2.52 0 4.93 1 6.74 2.74L21 8"/><path d="M21 3v5h-5"/></svg>',
    plus: '<svg class="ico ico-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"><path d="M12 5v14M5 12h14"/></svg>',
    back: '<svg class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M15 18l-6-6 6-6"/></svg>',
    expand: '<svg class="ico ico-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M7 17L17 7M9 7h8v8"/></svg>',
    maximize: '<svg class="ico ico-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M15 3h6v6M9 21H3v-6M21 3l-7 7M3 21l7-7"/></svg>',
    eye: '<svg class="ico ico-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7S2 12 2 12z"/><circle cx="12" cy="12" r="3"/></svg>',
    cursor: '<svg class="ico ico-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M5 3l14 9-6 1.5L9.5 20 5 3z"/></svg>',
    lock: '<svg class="ico ico-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><rect x="4" y="11" width="16" height="10" rx="2"/><path d="M8 11V7a4 4 0 0 1 8 0v4"/></svg>',
    check: '<svg class="ico ico-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M5 13l4 4L19 7"/></svg>',
    x: '<svg class="ico ico-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"><path d="M6 6l12 12M18 6L6 18"/></svg>',
    alert: '<svg class="ico ico-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3L2 20h20L12 3z"/><path d="M12 9v5M12 17h.01"/></svg>',
    clip: '<svg class="ico ico-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><rect x="8" y="3" width="8" height="4" rx="1"/><path d="M8 5H6a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7a2 2 0 0 0-2-2h-2"/></svg>',
    camera: '<svg class="ico ico-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M4 8h4l2-3h4l2 3h4v11H4V8z"/><circle cx="12" cy="13" r="3"/></svg>',
    folder: '<svg class="ico ico-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7z"/></svg>',
    file: '<svg class="ico ico-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><path d="M14 2v6h6"/></svg>',
    circle: '<svg class="ico ico-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6"><circle cx="12" cy="12" r="7"/></svg>'
  };

  /* -------------------------------------------------------
     HELPERS (STRICT ESCAPING — ZERO RAW HTML INTERPOLATION)
     ------------------------------------------------------- */
  function esc(val) {
    if (val === null || val === undefined) return "";
    return String(val)
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;")
      .replace(/'/g, "&#39;");
  }

  function qs(id) { return document.getElementById(id); }

  var isPopover = document.documentElement.classList.contains("is-popover");

  function relTime(ts) {
    if (!ts) return "—";
    var d = typeof ts === "number" ? (ts < 1e12 ? ts * 1000 : ts) : Date.parse(ts);
    if (!d || isNaN(d)) return "—";
    var diff = Math.max(0, Math.floor((Date.now() - d) / 1000));
    if (diff < 5) return "just now";
    if (diff < 60) return diff + "s ago";
    if (diff < 3600) return Math.floor(diff / 60) + "m ago";
    if (diff < 86400) return Math.floor(diff / 3600) + "h ago";
    return Math.floor(diff / 86400) + "d ago";
  }

  function shortDur(msOrSec) {
    if (msOrSec === null || msOrSec === undefined) return "";
    var s = msOrSec;
    if (s > 1000) return (s / 1000).toFixed(1) + "s";
    if (s >= 100) return s + "ms";
    return s + "s";
  }

  function humanTool(tool) {
    var t = String(tool || "");
    var map = {
      remote_exec: "Ran a command",
      peer_handshake: "Checked laptop",
      capture_screen: "Grabbed screen snapshot",
      list_jobs: "Checked running tasks",
      read_job_logs: "Opened task logs",
      cancel_job: "Stopped a task",
      remote_file_read: "Read a file",
      remote_file_write: "Saved a file",
      remote_file_edit: "Edited a file",
      remote_file_stat: "Opened a folder",
      remote_file_transfer: "Sent a file",
      mouse_action: "Moved mouse",
      keyboard_action: "Typed on keyboard",
      list_windows: "Checked open apps",
      window_action: "Changed a window",
      process_list: "Checked running apps",
      process_kill: "Closed an app",
      clipboard_get: "Read clipboard",
      clipboard_set: "Copied text over",
      fs_ops: "Moved files",
      fs_search: "Searched files",
      recent_activity: "Checked recent moves"
    };
    return map[t] || t.replace(/_/g, " ") || "Did something";
  }

  function toastTimerRef() { return state._toastTimer; }
  function showToast(msg) {
    var el = qs("toast");
    el.textContent = msg;
    el.classList.remove("hidden");
    clearTimeout(toastTimerRef());
    state._toastTimer = setTimeout(function() {
      el.classList.add("hidden");
    }, 2400);
  }

  function currentTheme() {
    return document.documentElement.getAttribute("data-theme") === "light" ? "light" : "dark";
  }

  function applyTheme(t) {
    var next = t === "light" ? "light" : "dark";
    document.documentElement.setAttribute("data-theme", next);
    try { localStorage.setItem("antico_hub_theme", next); } catch (e) {}
    updateThemeButtons();
  }

  function toggleTheme() {
    applyTheme(currentTheme() === "dark" ? "light" : "dark");
  }

  function updateThemeButtons() {
    var icon = currentTheme() === "dark" ? ICONS.sun : ICONS.moon;
    var label = currentTheme() === "dark" ? "Switch to light" : "Switch to dark";
    ["pop-theme-btn", "hub-theme-btn", "live-theme-btn"].forEach(function(id) {
      var el = qs(id);
      if (el) {
        el.innerHTML = icon;
        el.title = label;
        el.setAttribute("aria-label", label);
      }
    });
  }

  /* -------------------------------------------------------
     STATE
     ------------------------------------------------------- */
  var state = {
    fleet: { nodes: [], discovered: [], activity: [], updated_at: null },
    loaded: false,
    view: "overview", // overview | screens | moves | laptops | live
    movesFilter: "all", // all | running | stuck
    movesSearch: "",
    activeNodeId: null,
    controlMode: "watch", // ALWAYS defaults to "watch" when opening any screen
    inspectorTab: "now",  // now | shell | files | apps
    activeMonitorId: 0,
    monitors: [],
    shellHistory: {},     // nodeId -> [{ cmd, out, ok, ms }]
    filesPath: {},        // nodeId -> path string
    filesEntries: {},     // nodeId -> entries[]
    appsData: {},         // nodeId -> { windows, procs }
    peekTimes: {},        // nodeId -> epoch ms
    peekUrls: {},         // nodeId -> object url or stamped path
    modal: null,          // null | { type, ... }
    cmdkIdx: 0,
    cmdkQuery: "",
    _sse: null,
    _peekTimer: null,
    _toastTimer: null,
    _dragging: null,
    _lastMoveTs: 0,
    _lastWheelTs: 0,
    _streamActive: false
  };

  /* -------------------------------------------------------
     NORMALIZATION HELPERS
     ------------------------------------------------------- */
  function nodeId(n) { return String(n.id || n.name || ""); }
  function nodeOnline(n) { return !!n.online; }
  function nodeLatency(n) {
    if (typeof n.latency_ms === "number") return Math.round(n.latency_ms);
    if (typeof n.latency === "number") return Math.round(n.latency);
    return null;
  }
  function nodeMetrics(n) {
    var m = n.metrics || n.hardware || {};
    function pick(keys) {
      for (var i = 0; i < keys.length; i++) {
        var v = m[keys[i]];
        if (typeof v === "number" && isFinite(v)) return Math.max(0, Math.min(100, Math.round(v)));
      }
      return null;
    }
    return {
      cpu: pick(["cpu_pct", "cpu_percent", "cpu"]),
      gpu: pick(["gpu_pct", "gpu_percent", "gpu", "gpu_util"]),
      mem: pick(["mem_pct", "memory_percent", "ram_pct", "memory_pct"]),
      battery: pick(["battery_pct", "battery_percent", "battery"]),
      power: m.power || (m.plugged_in === true ? "Plugged in" : m.plugged_in === false ? "On battery" : null),
      sleepLock: m.keep_awake === true ? "Kept awake" : m.keep_awake === false ? "Normal" : "Kept awake"
    };
  }
  function nodeJobs(n) {
    if (Array.isArray(n.jobs)) return n.jobs;
    return [];
  }
  function isRunningJob(j) {
    var s = String(j.status || j.state || "").toLowerCase();
    return s === "running" || s === "queued" || s === "active";
  }
  function isFailedJob(j) {
    var s = String(j.status || j.state || "").toLowerCase();
    return s === "failed" || s === "error" || s === "timeout" || s === "timed_out" || s === "stuck";
  }
  function jobId(j) { return String(j.job_id || j.id || ""); }
  function jobLabel(j) {
    return String(j.summary || j.label || j.command || j.cmd || "Running task");
  }
  function findNode(id) {
    var arr = state.fleet.nodes || [];
    for (var i = 0; i < arr.length; i++) {
      if (nodeId(arr[i]) === id) return arr[i];
    }
    return null;
  }
  function allRunningJobs() {
    var out = [];
    (state.fleet.nodes || []).forEach(function(n) {
      var id = nodeId(n);
      nodeJobs(n).forEach(function(j) {
        if (isRunningJob(j)) {
          out.push({ node: id, job: j });
        }
      });
    });
    return out;
  }
  function discoveredList() {
    var raw = state.fleet.discovered;
    return Array.isArray(raw) ? raw : [];
  }
  function discName(d) {
    return String(d.name || d.hostname || d.host || d.id || "new-laptop");
  }
  function discAddr(d) {
    return String(d.peer_url || d.dns_name || d.address || d.ip || "");
  }

  function combinedMoves() {
    var rows = [];
    var seenJobs = {};
    (state.fleet.nodes || []).forEach(function(n) {
      var nid = nodeId(n);
      nodeJobs(n).forEach(function(j) {
        var jid = jobId(j);
        if (jid) seenJobs[nid + ":" + jid] = true;
        var st = String(j.status || j.state || "done").toLowerCase();
        var kind = isRunningJob(j) ? "running" : isFailedJob(j) ? "stuck" : st === "cancelled" || st === "canceled" ? "cancelled" : "done";
        rows.push({
          kind: kind,
          node: nid,
          desc: jobLabel(j),
          who: j.caller ? ("by " + j.caller) : "by agent",
          when: j.elapsed_ms ? shortDur(j.elapsed_ms) : relTime(j.started_at || j.created_at || j.updated_at),
          ts: Date.parse(j.started_at || j.created_at || j.updated_at || "") || 0,
          jobId: jid,
          command: j.command || j.cmd || "",
          error: j.error || ""
        });
      });
    });
    (state.fleet.activity || []).forEach(function(a) {
      var nid = String(a.node_id || a.node || "");
      var ok = a.ok !== false && !a.error;
      rows.push({
        kind: ok ? "done" : "stuck",
        node: nid,
        desc: humanTool(a.tool || a.action),
        who: a.caller ? ("by " + a.caller) : "by you",
        when: typeof a.elapsed_ms === "number" ? shortDur(a.elapsed_ms) : relTime(a.timestamp || a.ts),
        ts: Date.parse(a.timestamp || a.ts || "") || 0,
        jobId: "",
        command: "",
        error: a.error || ""
      });
    });
    rows.sort(function(a, b) {
      if (a.kind === "running" && b.kind !== "running") return -1;
      if (b.kind === "running" && a.kind !== "running") return 1;
      return b.ts - a.ts;
    });
    return rows;
  }

  /* -------------------------------------------------------
     NETWORK CALLS (SAME-ORIGIN ONLY)
     ------------------------------------------------------- */
  async function apiGet(path) {
    var r = await fetch(path, { headers: { "Accept": "application/json" } });
    if (!r.ok) throw new Error("Could not load right now.");
    return r.json();
  }

  async function apiPost(path, body) {
    var r = await fetch(path, {
      method: "POST",
      headers: { "Content-Type": "application/json", "Accept": "application/json" },
      body: JSON.stringify(body || {})
    });
    var data = null;
    try { data = await r.json(); } catch (e) {}
    if (!r.ok) {
      var msg = (data && (data.error || data.message)) || "Something didn't go through.";
      throw new Error(String(msg));
    }
    return data;
  }

  async function nodeAction(id, tool, args) {
    return apiPost("/api/nodes/" + encodeURIComponent(id) + "/action", {
      tool: tool,
      args: args || {}
    });
  }

  function unwrapToolResult(res) {
    if (!res) return null;
    if (res.ok === false) throw new Error(res.error || "Action didn't finish.");
    var v = res.result !== undefined ? res.result : res;
    if (v && Array.isArray(v.content) && v.content[0] && typeof v.content[0].text === "string") {
      try { return JSON.parse(v.content[0].text); } catch (e) { return { text: v.content[0].text }; }
    }
    return v;
  }

  async function loadFleet() {
    try {
      var data = await apiGet("/api/fleet");
      applyFleet(data);
    } catch (e) {
      state.loaded = true;
      render();
    }
  }

  function applyFleet(data) {
    if (!data || typeof data !== "object") return;
    state.fleet = {
      nodes: Array.isArray(data.nodes) ? data.nodes : [],
      discovered: Array.isArray(data.discovered) ? data.discovered : [],
      activity: Array.isArray(data.activity) ? data.activity : [],
      updated_at: data.updated_at || null
    };
    state.loaded = true;
    render();
    if (!isPopover && (state.view === "overview" || state.view === "screens")) {
      schedulePeekLoop();
    }
  }

  function connectEvents() {
    if (state._sse) {
      try { state._sse.close(); } catch (e) {}
    }
    try {
      var es = new EventSource("/api/events");
      es.onmessage = function(ev) {
        try {
          var payload = JSON.parse(ev.data);
          applyFleet(payload);
        } catch (e) {}
      };
      es.addEventListener("fleet", function(ev) {
        try {
          var payload = JSON.parse(ev.data);
          applyFleet(payload);
        } catch (e) {}
      });
      es.onerror = function() {
        // Browser auto-reconnects gently; no spammy error banner needed.
      };
      state._sse = es;
    } catch (e) {}
  }

  /* -------------------------------------------------------
     ON-DEMAND OVERVIEW SNAPSHOTS (EVERY ~10s, NO 24/7 VIDEO)
     ------------------------------------------------------- */
  function stopPeekLoop() {
    if (state._peekTimer) {
      clearInterval(state._peekTimer);
      state._peekTimer = null;
    }
  }

  function schedulePeekLoop() {
    if (isPopover || state._peekTimer) return;
    refreshPeeks();
    state._peekTimer = setInterval(function() {
      if (document.visibilityState !== "visible") return;
      if (state.view !== "overview" && state.view !== "screens") return;
      refreshPeeks();
    }, 10000);
  }

  function refreshPeeks() {
    if (isPopover || document.visibilityState !== "visible") return;
    if (state.view !== "overview" && state.view !== "screens") return;
    var nodes = (state.fleet.nodes || []).filter(nodeOnline);
    nodes.forEach(function(n) {
      var id = nodeId(n);
      if (!id) return;
      var now = Date.now();
      var img = document.querySelector('img[data-peek-id="' + cssEsc(id) + '"]');
      if (!img) return;
      var url = "/api/nodes/" + encodeURIComponent(id) + "/screen?max_width=520&t=" + now;
      var loader = new Image();
      loader.onload = function() {
        state.peekUrls[id] = url;
        state.peekTimes[id] = Date.now();
        var target = document.querySelector('img[data-peek-id="' + cssEsc(id) + '"]');
        var ph = document.querySelector('[data-peek-ph="' + cssEsc(id) + '"]');
        var badge = document.querySelector('[data-peek-age="' + cssEsc(id) + '"]');
        if (target) {
          target.src = url;
          target.classList.remove("hidden");
        }
        if (ph) ph.classList.add("hidden");
        if (badge) badge.textContent = "PEEK · just now";
      };
      loader.src = url;
    });
  }

  function cssEsc(s) {
    return String(s).replace(/\\/g, "\\\\").replace(/"/g, '\\"');
  }

  /* -------------------------------------------------------
     NAVIGATION & LIVE STREAM LIFECYCLE
     ------------------------------------------------------- */
  function openFullHub(hash) {
    var target = window.location.pathname + (hash ? "#" + hash : "");
    window.open(target, "_blank", "noopener");
  }

  function stopLiveStream() {
    var img = qs("live-stream-img");
    if (img) {
      img.onload = null;
      img.onerror = null;
      img.removeAttribute("src");
    }
    state._streamActive = false;
  }

  function startLiveStream(id) {
    stopLiveStream();
    var img = qs("live-stream-img");
    var empty = qs("stage-empty");
    var emptyText = qs("stage-empty-text");
    if (!img || !id) return;
    empty.classList.add("hidden");
    var q = "?monitor_id=" + encodeURIComponent(String(state.activeMonitorId || 0)) + "&max_width=1440&fps=4&t=" + Date.now();
    var src = "/api/nodes/" + encodeURIComponent(id) + "/stream" + q;
    state._streamActive = true;
    img.onerror = function() {
      if (!state._streamActive) return;
      emptyText.textContent = "Screen feed paused — laptop might be asleep.";
      empty.classList.remove("hidden");
    };
    img.onload = function() {
      empty.classList.add("hidden");
    };
    img.src = src;
  }

  function setView(view, opts) {
    if (state.view === "live" && view !== "live") {
      stopLiveStream();
    }
    state.view = view;
    if (view === "overview" || view === "screens") {
      schedulePeekLoop();
      setTimeout(refreshPeeks, 60);
    } else {
      stopPeekLoop();
    }
    if (opts && opts.nodeId) {
      state.activeNodeId = opts.nodeId;
    }
    render();
  }

  function openLive(id, tab) {
    if (isPopover) {
      var query = "live:" + encodeURIComponent(id) + (tab ? ":" + tab : "");
      openFullHub(query);
      return;
    }
    stopPeekLoop();
    state.activeNodeId = id;
    state.controlMode = "watch"; // ALWAYS start safely in Watch only!
    state.inspectorTab = tab || "now";
    state.activeMonitorId = 0;
    state.monitors = [];
    state.view = "live";
    render();
    startLiveStream(id);
    loadMonitors(id);
    if (state.inspectorTab === "files") loadFiles(id);
    if (state.inspectorTab === "apps") loadApps(id);
    updateInspector();
  }

  function setControlMode(mode) {
    state.controlMode = mode === "control" ? "control" : "watch";
    var w = qs("mode-watch-btn");
    var c = qs("mode-ctrl-btn");
    var pill = qs("stage-pill-text");
    var hint = qs("stage-lock-hint");
    var canvas = qs("stage-canvas");
    var controlling = state.controlMode === "control";
    if (w) w.classList.toggle("active", !controlling);
    if (c) c.classList.toggle("active", controlling);
    if (pill) pill.textContent = controlling ? "LIVE · IN CONTROL" : "LIVE · WATCHING SAFE";
    if (hint) hint.textContent = controlling ? "You have control · press Esc to watch" : "Clicks are locked until Take control";
    if (canvas) {
      canvas.classList.toggle("controlling", controlling);
      if (controlling) canvas.focus();
    }
  }

  async function loadMonitors(id) {
    try {
      var res = unwrapToolResult(await nodeAction(id, "list_monitors", {}));
      var list = Array.isArray(res) ? res : (res && Array.isArray(res.monitors) ? res.monitors : []);
      if (list.length > 0) {
        state.monitors = list;
        var sel = qs("display-picker");
        if (sel) {
          sel.innerHTML = list.map(function(m, idx) {
            var mid = m.id !== undefined ? m.id : idx;
            var label = "Display " + (idx + 1) + (m.width && m.height ? " (" + m.width + "×" + m.height + ")" : "");
            return '<option value="' + esc(mid) + '">' + esc(label) + '</option>';
          }).join("");
          sel.value = String(state.activeMonitorId || 0);
        }
        updateLiveMeta();
      }
    } catch (e) {}
  }

  function updateLiveMeta() {
    var n = findNode(state.activeNodeId);
    var meta = qs("live-meta");
    if (!meta || !n) return;
    var parts = [];
    var lat = nodeLatency(n);
    if (lat !== null) parts.push(lat + " ms");
    var m = state.monitors[0];
    for (var i = 0; i < state.monitors.length; i++) {
      if (String(state.monitors[i].id) === String(state.activeMonitorId)) { m = state.monitors[i]; break; }
    }
    if (m && m.width && m.height) parts.push("Display " + ((m.id !== undefined ? Number(m.id) : 0) + 1) + " (" + m.width + " × " + m.height + ")");
    else if (!nodeOnline(n)) parts.push("Asleep");
    meta.textContent = parts.join(" · ");
  }

  /* -------------------------------------------------------
     REMOTE INPUT MAPPING (ONLY WHEN TAKE CONTROL IS ON)
     ------------------------------------------------------- */
  function mapPointerToRemote(ev) {
    var img = qs("live-stream-img");
    if (!img || !img.naturalWidth || !img.naturalHeight) return null;
    var rect = img.getBoundingClientRect();
    var natRatio = img.naturalWidth / img.naturalHeight;
    var boxRatio = rect.width / rect.height;
    var drawW = rect.width, drawH = rect.height, offX = 0, offY = 0;
    if (boxRatio > natRatio) {
      drawW = rect.height * natRatio;
      offX = (rect.width - drawW) / 2;
    } else {
      drawH = rect.width / natRatio;
      offY = (rect.height - drawH) / 2;
    }
    var relX = (ev.clientX - rect.left - offX) / drawW;
    var relY = (ev.clientY - rect.top - offY) / drawH;
    if (relX < 0 || relX > 1 || relY < 0 || relY > 1) return null;

    var mon = null;
    for (var i = 0; i < state.monitors.length; i++) {
      if (String(state.monitors[i].id) === String(state.activeMonitorId)) { mon = state.monitors[i]; break; }
    }
    var w = mon && mon.width ? mon.width : img.naturalWidth;
    var h = mon && mon.height ? mon.height : img.naturalHeight;
    var baseX = mon && typeof mon.x === "number" ? mon.x : 0;
    var baseY = mon && typeof mon.y === "number" ? mon.y : 0;
    return {
      x: Math.round(baseX + relX * w),
      y: Math.round(baseY + relY * h)
    };
  }

  function wireLiveCanvas() {
    var canvas = qs("stage-canvas");
    if (!canvas) return;

    canvas.addEventListener("mousedown", function(ev) {
      if (state.view !== "live" || !state.activeNodeId) return;
      if (state.controlMode !== "control") {
        showToast("Switch to Take control to click");
        return;
      }
      var pt = mapPointerToRemote(ev);
      if (!pt) return;
      ev.preventDefault();
      canvas.focus();
      state._dragging = { x: pt.x, y: pt.y, button: ev.button === 2 ? "right" : ev.button === 1 ? "middle" : "left", moved: false };
    });

    canvas.addEventListener("mousemove", function(ev) {
      if (state.controlMode !== "control" || !state._dragging) return;
      var pt = mapPointerToRemote(ev);
      if (!pt) return;
      if (Math.abs(pt.x - state._dragging.x) > 6 || Math.abs(pt.y - state._dragging.y) > 6) {
        state._dragging.moved = true;
      }
    });

    canvas.addEventListener("mouseup", function(ev) {
      if (state.controlMode !== "control" || !state._dragging || !state.activeNodeId) return;
      var start = state._dragging;
      state._dragging = null;
      var pt = mapPointerToRemote(ev) || { x: start.x, y: start.y };
      if (start.moved) {
        nodeAction(state.activeNodeId, "mouse_action", {
          action: "drag", x: start.x, y: start.y, x2: pt.x, y2: pt.y, button: start.button
        }).catch(function() {});
      } else {
        nodeAction(state.activeNodeId, "mouse_action", {
          action: "click", x: pt.x, y: pt.y, button: start.button
        }).catch(function() {});
      }
    });

    canvas.addEventListener("dblclick", function(ev) {
      if (state.controlMode !== "control" || !state.activeNodeId) return;
      var pt = mapPointerToRemote(ev);
      if (!pt) return;
      ev.preventDefault();
      nodeAction(state.activeNodeId, "mouse_action", {
        action: "double_click", x: pt.x, y: pt.y, button: "left"
      }).catch(function() {});
    });

    canvas.addEventListener("contextmenu", function(ev) {
      if (state.controlMode === "control") ev.preventDefault();
    });

    canvas.addEventListener("wheel", function(ev) {
      if (state.controlMode !== "control" || !state.activeNodeId) return;
      var now = Date.now();
      if (now - state._lastWheelTs < 80) return;
      state._lastWheelTs = now;
      ev.preventDefault();
      var pt = mapPointerToRemote(ev);
      var dy = ev.deltaY > 0 ? -3 : 3;
      var dx = ev.deltaX > 0 ? 2 : (ev.deltaX < 0 ? -2 : 0);
      var payload = { action: "scroll", dx: dx, dy: dy };
      if (pt) { payload.x = pt.x; payload.y = pt.y; }
      nodeAction(state.activeNodeId, "mouse_action", payload).catch(function() {});
    }, { passive: false });

    canvas.addEventListener("keydown", function(ev) {
      if (state.controlMode !== "control" || !state.activeNodeId) return;
      if (ev.key === "Escape") {
        setControlMode("watch");
        showToast("Back to watch only");
        return;
      }
      if ((ev.metaKey || ev.ctrlKey) && ev.key.toLowerCase() === "k") return;
      ev.preventDefault();
      var mods = [];
      if (ev.ctrlKey) mods.push("ctrl");
      if (ev.altKey) mods.push("alt");
      if (ev.shiftKey && ev.key.length > 1) mods.push("shift");
      if (ev.metaKey) mods.push("win");

      if (ev.key === "Control" || ev.key === "Alt" || ev.key === "Shift" || ev.key === "Meta") return;

      if (mods.length > 0) {
        mods.push(ev.key.toLowerCase());
        nodeAction(state.activeNodeId, "keyboard_action", { action: "hotkey", keys: mods }).catch(function() {});
      } else if (ev.key.length === 1) {
        nodeAction(state.activeNodeId, "keyboard_action", { action: "type", text: ev.key }).catch(function() {});
      } else {
        var keyMap = {
          Enter: "enter", Backspace: "backspace", Tab: "tab", Delete: "delete",
          ArrowUp: "up", ArrowDown: "down", ArrowLeft: "left", ArrowRight: "right",
          Home: "home", End: "end", PageUp: "pageup", PageDown: "pagedown", " ": "space"
        };
        var k = keyMap[ev.key] || ev.key.toLowerCase();
        nodeAction(state.activeNodeId, "keyboard_action", { action: "press", keys: [k] }).catch(function() {});
      }
    });

    // Drag-and-drop file upload onto screen stage
    canvas.addEventListener("dragover", function(ev) {
      if (!state.activeNodeId) return;
      ev.preventDefault();
      canvas.classList.add("dragover");
    });
    canvas.addEventListener("dragleave", function() {
      canvas.classList.remove("dragover");
    });
    canvas.addEventListener("drop", function(ev) {
      ev.preventDefault();
      canvas.classList.remove("dragover");
      if (!state.activeNodeId || !ev.dataTransfer || !ev.dataTransfer.files || !ev.dataTransfer.files.length) return;
      sendDroppedFile(state.activeNodeId, ev.dataTransfer.files[0]);
    });
  }

  function sendDroppedFile(id, file) {
    if (file.size > 15 * 1024 * 1024) {
      showToast("File is too big (15 MB max)");
      return;
    }
    showToast("Sending " + file.name + "…");
    var reader = new FileReader();
    reader.onload = function() {
      var res = String(reader.result || "");
      var idx = res.indexOf(",");
      var b64 = idx >= 0 ? res.slice(idx + 1) : res;
      nodeAction(id, "remote_file_transfer", {
        direction: "upload",
        path: file.name,
        content_base64: b64
      }).then(function() {
        showToast("Sent " + file.name);
      }).catch(function(err) {
        showToast(err.message || "Couldn't send file");
      });
    };
    reader.readAsDataURL(file);
  }

  /* -------------------------------------------------------
     RENDER: POPOVER
     ------------------------------------------------------- */
  function renderPopover() {
    var nodes = state.fleet.nodes || [];
    var onCount = nodes.filter(nodeOnline).length;
    var offCount = nodes.length - onCount;

    qs("pop-brand").innerHTML = brandMark(18) + '<span>antico</span>';
    qs("pop-expand-btn").innerHTML = ICONS.expand;
    qs("pop-repair-btn").innerHTML = ICONS.refresh + '<span>Fix &amp; reconnect</span>';
    qs("pop-open-hub-btn").innerHTML = '<span>Open hub</span>' + ICONS.expand;

    var dot = qs("pop-dot");
    var st = qs("pop-status-text");
    if (!state.loaded) {
      dot.className = "dot pulse";
      st.textContent = "Checking…";
    } else if (nodes.length === 0) {
      dot.className = "dot off";
      st.textContent = "Ready to link";
    } else if (offCount === 0) {
      dot.className = "dot";
      st.textContent = "All good";
    } else if (onCount === 0) {
      dot.className = "dot off";
      st.textContent = "All asleep";
    } else {
      dot.className = "dot";
      st.textContent = offCount + " asleep";
    }

    qs("pop-counts").textContent = nodes.length === 0 ? "0 linked" : (onCount + " on · " + offCount + " asleep");

    var list = qs("pop-laptops");
    if (nodes.length === 0) {
      list.innerHTML = '<div class="pop-card asleep"><div class="nm">' + ICONS.laptop + '<span>No laptops linked yet</span></div><button class="btn primary sm full" data-act="open-pair">Link a laptop</button></div>';
    } else {
      list.innerHTML = nodes.map(function(n, idx) {
        var id = nodeId(n);
        var on = nodeOnline(n);
        var lat = nodeLatency(n);
        var m = nodeMetrics(n);
        var jobs = nodeJobs(n).filter(isRunningJob);
        if (!on) {
          return '<div class="pop-card asleep">' +
            '<div class="row-top">' +
              '<div><div class="nm"><span class="dot off"></span><span class="truncate">' + esc(id) + '</span></div>' +
              '<div class="meta">Asleep · ' + esc(relTime(n.last_seen)) + '</div></div>' +
              '<button class="btn sm" data-act="check-all">Check</button>' +
            '</div></div>';
        }
        var subParts = [];
        if (lat !== null) subParts.push(lat + " ms");
        if (m.power) subParts.push(m.power.toLowerCase());
        subParts.push(jobs.length ? "busy" : "just chilling");
        var pctVal = m.gpu !== null ? m.gpu : m.cpu;
        return '<div class="pop-card">' +
          '<div class="row-top">' +
            '<div style="min-width:0;"><div class="nm"><span class="dot"></span><span class="truncate">' + esc(id) + '</span></div>' +
            '<div class="meta truncate">' + esc(subParts.join(" · ")) + '</div></div>' +
            (pctVal !== null ? '<span class="pct">' + esc(pctVal) + '%</span>' : '') +
          '</div>' +
          '<div class="btns">' +
            '<button class="btn ' + (idx === 0 ? 'primary' : '') + ' sm main" data-act="open-live" data-id="' + esc(id) + '">' + ICONS.monitor + '<span>See screen</span></button>' +
            '<button class="btn sm" data-act="open-shell" data-id="' + esc(id) + '">' + ICONS.terminal + '<span>Shell</span></button>' +
          '</div></div>';
      }).join("");
    }

    var nearby = discoveredList();
    var nearbyEl = qs("pop-nearby");
    if (nearby.length > 0) {
      var d = nearby[0];
      nearbyEl.innerHTML = '<div class="pop-card nearby">' +
        '<div style="min-width:0;"><div class="nm">' + ICONS.plus + '<span class="truncate">Found ' + esc(discName(d)) + '</span></div>' +
        '<div class="meta">New laptop on your line</div></div>' +
        '<button class="btn primary sm" data-act="open-pair" data-name="' + esc(d.id || discName(d)) + '" data-addr="' + esc(discAddr(d)) + '">Link it</button>' +
      '</div>';
    } else {
      nearbyEl.innerHTML = "";
    }

    var running = allRunningJobs();
    qs("pop-jobs-count").textContent = running.length + " running";
    var jobsEl = qs("pop-jobs");
    if (running.length === 0) {
      jobsEl.innerHTML = '<div class="pop-job"><div><div class="t">All quiet</div><div class="s">Nothing running right now.</div></div></div>';
    } else {
      jobsEl.innerHTML = running.slice(0, 4).map(function(item) {
        var j = item.job;
        var jid = jobId(j);
        return '<div class="pop-job">' +
          '<div style="min-width:0;"><div class="t truncate">' + esc(jobLabel(j)) + ' on ' + esc(item.node) + '</div>' +
          '<div class="s">' + esc(j.caller ? "Started by " + j.caller : "Running") + ' · ' + esc(relTime(j.started_at || j.created_at)) + '</div></div>' +
          '<button class="btn sm" data-act="stop-job" data-id="' + esc(item.node) + '" data-job="' + esc(jid) + '">Stop</button>' +
        '</div>';
      }).join("");
    }
  }

  /* -------------------------------------------------------
     RENDER: FULL HUB
     ------------------------------------------------------- */
  function renderHubChrome() {
    qs("hub-home-btn").innerHTML = brandMark(18) + '<span>antico</span><span class="brand-sub">hub</span>';
    qs("cmdk-trigger-inner").innerHTML = ICONS.search + '<span class="truncate">Jump to a laptop or run stuff…</span>';
    qs("hub-repair-btn").innerHTML = ICONS.refresh + '<span>Fix &amp; reconnect</span>';
    qs("live-back-btn").innerHTML = ICONS.back;
    qs("mode-watch-btn").innerHTML = ICONS.eye + '<span>Watch only</span>';
    qs("mode-ctrl-btn").innerHTML = ICONS.cursor + '<span>Take control</span>';
    qs("live-snap-btn").innerHTML = ICONS.camera + '<span>Snap</span>';
    qs("live-expand-btn").innerHTML = ICONS.maximize;
    qs("paste-text-btn").innerHTML = ICONS.clip + '<span>Paste text</span>';
  }

  function renderSidebar() {
    var nodes = state.fleet.nodes || [];
    var running = allRunningJobs().length;
    var navItems = [
      { id: "overview", label: "Overview", icon: ICONS.grid },
      { id: "screens", label: "Live screens", icon: ICONS.monitor },
      { id: "moves", label: "Recent moves", icon: ICONS.activity, badge: running > 0 ? running : 0 },
      { id: "laptops", label: "Laptops", icon: ICONS.laptop }
    ];
    qs("sidebar-nav").innerHTML = navItems.map(function(item) {
      return '<button class="nav-item ' + (state.view === item.id ? "active" : "") + '" data-nav="' + item.id + '">' +
        '<span class="left">' + item.icon + '<span>' + item.label + '</span></span>' +
        (item.badge ? '<span class="nav-count">' + esc(item.badge) + '</span>' : '') +
      '</button>';
    }).join("");

    var quickEl = qs("sidebar-quick");
    if (nodes.length === 0) {
      quickEl.innerHTML = '<div style="padding:4px 10px;font-size:12px;color:var(--subtle);">None linked yet</div>';
    } else {
      quickEl.innerHTML = nodes.map(function(n) {
        var id = nodeId(n);
        var on = nodeOnline(n);
        var lat = nodeLatency(n);
        return '<button class="quick-item" data-act="open-live" data-id="' + esc(id) + '">' +
          '<span class="left"><span class="dot ' + (on ? "" : "off") + '"></span><span class="truncate">' + esc(id) + '</span></span>' +
          '<span class="ping">' + (on && lat !== null ? esc(lat) + " ms" : "—") + '</span>' +
        '</button>';
      }).join("");
    }

    var nearby = discoveredList();
    var nbEl = qs("sidebar-nearby");
    if (nearby.length > 0) {
      var d = nearby[0];
      nbEl.innerHTML = '<div class="nearby-card">' +
        '<div class="t"><span class="dot"></span><span>New laptop nearby</span></div>' +
        '<div class="d">' + esc(discName(d)) + ' is online and waiting to link up.</div>' +
        '<button class="btn primary sm full" data-act="open-pair" data-name="' + esc(d.id || discName(d)) + '" data-addr="' + esc(discAddr(d)) + '">Link it</button>' +
      '</div>';
    } else {
      nbEl.innerHTML = "";
    }
  }

  function laptopCardHtml(n, large) {
    var id = nodeId(n);
    var on = nodeOnline(n);
    var lat = nodeLatency(n);
    var m = nodeMetrics(n);
    var jobs = nodeJobs(n).filter(isRunningJob);
    var peekUrl = state.peekUrls[id] || "";
    var ageLabel = state.peekTimes[id] ? ("PEEK · " + relTime(state.peekTimes[id])) : "PEEK";

    if (!on) {
      return '<article class="lcard asleep">' +
        '<div class="peek-frame asleep-box">' +
          '<div class="peek-placeholder">' + ICONS.moon + '<span>Laptop\'s asleep</span></div>' +
        '</div>' +
        '<div class="lcard-head">' +
          '<div class="lcard-name"><span class="dot off"></span><span class="truncate">' + esc(id) + '</span></div>' +
          '<span class="lcard-ping">' + esc(relTime(n.last_seen)) + '</span>' +
        '</div>' +
        '<div class="meter-row"><span>Last seen</span><span class="meter-vals">' + esc(m.battery !== null ? ("Battery " + m.battery + "%") : "Resting") + '</span></div>' +
        '<div class="lcard-status">Probably lid closed</div>' +
        '<div class="lcard-actions">' +
          '<button class="btn sm main" data-act="check-all">Check again</button>' +
        '</div>' +
      '</article>';
    }

    var primaryLoad = m.gpu !== null ? m.gpu : (m.cpu !== null ? m.cpu : 0);
    var meterVals = [];
    if (m.cpu !== null) meterVals.push("Processor " + m.cpu + "%");
    if (m.gpu !== null) meterVals.push("Graphics " + m.gpu + "%");
    var jobText = jobs.length > 0 ? jobLabel(jobs[0]) : "Just hanging out";

    return '<article class="lcard">' +
      '<div class="peek-frame" data-act="open-live" data-id="' + esc(id) + '">' +
        '<img data-peek-id="' + esc(id) + '" class="' + (peekUrl ? "" : "hidden") + '" src="' + esc(peekUrl) + '" alt="' + esc(id) + ' preview" />' +
        '<div class="peek-placeholder ' + (peekUrl ? "hidden" : "") + '" data-peek-ph="' + esc(id) + '">' + ICONS.monitor + '<span>Opening preview…</span></div>' +
        '<span class="peek-badge" data-peek-age="' + esc(id) + '">' + esc(ageLabel) + '</span>' +
      '</div>' +
      '<div class="lcard-head">' +
        '<div class="lcard-name"><span class="dot"></span><span class="truncate">' + esc(id) + '</span></div>' +
        '<span class="lcard-ping">' + (lat !== null ? esc(lat) + " ms · direct" : "Online") + '</span>' +
      '</div>' +
      (large ? '' : (
        '<div class="meter-row"><span>Load</span><span class="meter-vals">' + esc(meterVals.length ? meterVals.join(" · ") : "Quiet") + '</span></div>' +
        '<div class="bar-track"><div class="bar-fill" style="width:' + esc(primaryLoad) + '%"></div></div>' +
        '<div class="lcard-status truncate">' + esc(jobText) + '</div>'
      )) +
      '<div class="lcard-actions">' +
        '<button class="btn primary sm main" data-act="open-live" data-id="' + esc(id) + '">' + ICONS.monitor + '<span>See screen</span></button>' +
        '<button class="btn icon sm" data-act="open-shell" data-id="' + esc(id) + '" title="Open shell" aria-label="Open shell">' + ICONS.terminal + '</button>' +
      '</div>' +
    '</article>';
  }

  function movesPanelHtml(maxRows, showSearch) {
    var all = combinedMoves();
    var filter = state.movesFilter;
    var q = state.movesSearch.trim().toLowerCase();
    var filtered = all.filter(function(r) {
      if (filter === "running" && r.kind !== "running") return false;
      if (filter === "stuck" && r.kind !== "stuck") return false;
      if (q && (r.node + " " + r.desc + " " + r.who).toLowerCase().indexOf(q) === -1) return false;
      return true;
    });
    if (maxRows) filtered = filtered.slice(0, maxRows);

    var rowsHtml = filtered.length === 0
      ? '<div class="moves-empty">Nothing matching here yet.</div>'
      : filtered.map(function(r) {
          var glyph = r.kind === "running" ? '<span class="dot pulse"></span>'
            : r.kind === "stuck" ? ICONS.alert
            : r.kind === "cancelled" ? ICONS.x
            : ICONS.check;
          var btn = "";
          if (r.kind === "running" && r.jobId) {
            btn = '<button class="btn xs" data-act="stop-job" data-id="' + esc(r.node) + '" data-job="' + esc(r.jobId) + '">Stop</button>';
          } else if (r.kind === "stuck" && r.command) {
            btn = '<button class="btn xs" data-act="retry-job" data-id="' + esc(r.node) + '" data-cmd="' + esc(r.command) + '">Retry</button>';
          } else if (r.jobId) {
            btn = '<button class="btn xs" data-act="show-logs" data-id="' + esc(r.node) + '" data-job="' + esc(r.jobId) + '">Logs</button>';
          } else {
            btn = '<button class="btn xs ghost" data-act="open-live" data-id="' + esc(r.node) + '">Open</button>';
          }
          return '<div class="move-row">' +
            '<span style="display:flex;align-items:center;justify-content:center;color:var(--muted);">' + glyph + '</span>' +
            '<span class="move-host">' + esc(r.node) + '</span>' +
            '<span class="move-desc" title="' + esc(r.error || r.desc) + '">' + esc(r.desc) + '</span>' +
            '<span class="move-meta">' + esc(r.who) + (r.when ? ' · ' + esc(r.when) : '') + '</span>' +
            '<span>' + btn + '</span>' +
          '</div>';
        }).join("");

    return '<section class="section-card">' +
      '<div class="section-head">' +
        '<div class="section-title"><h2>Recent moves</h2><span>Every command from you and your agents</span></div>' +
        '<div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap;">' +
          (showSearch ? '<input id="moves-search-input" type="text" value="' + esc(state.movesSearch) + '" placeholder="Filter moves…" style="height:28px;padding:0 9px;border-radius:7px;border:1px solid var(--border);background:var(--bg);font-size:12px;width:180px;" />' : '') +
          '<div class="seg" role="group" aria-label="Filter recent moves">' +
            '<button data-mfilter="all" class="' + (filter === "all" ? "active" : "") + '">All</button>' +
            '<button data-mfilter="running" class="' + (filter === "running" ? "active" : "") + '">Running</button>' +
            '<button data-mfilter="stuck" class="' + (filter === "stuck" ? "active" : "") + '">Stuck</button>' +
          '</div>' +
        '</div>' +
      '</div>' +
      '<div class="moves-list">' + rowsHtml + '</div>' +
    '</section>';
  }

  function renderMainView() {
    var nodes = state.fleet.nodes || [];
    var onCount = nodes.filter(nodeOnline).length;
    var offCount = nodes.length - onCount;
    var runningCount = allRunningJobs().length;
    var el = qs("main-view");

    if (state.view === "overview") {
      var headline = "Yo, everything's chill";
      if (!state.loaded) headline = "Waking up your hub…";
      else if (nodes.length === 0) headline = "Link your first laptop";
      else if (onCount === 0) headline = "Everything's asleep right now";
      else if (offCount > 0) headline = "Mostly chill — " + offCount + " asleep";

      var sub = nodes.length === 0
        ? "Drop in a laptop name, link address, and secret code to get rolling."
        : (onCount + (onCount === 1 ? " laptop linked and humming" : " laptops linked and humming") +
          (runningCount > 0 ? (" · " + runningCount + (runningCount === 1 ? " thing running right now" : " things running right now")) : " · nothing running right now"));

      var cards = nodes.length === 0
        ? '<div class="empty-card">' + brandMark(40) +
          '<h3>No laptops linked yet</h3>' +
          '<p>Hit Link laptop whenever you want to connect your first machine.</p>' +
          '<button class="btn primary" data-act="open-pair">' + ICONS.plus + '<span>Link laptop</span></button></div>'
        : nodes.map(function(n) { return laptopCardHtml(n, false); }).join("");

      el.innerHTML =
        '<div class="hero">' +
          '<div><h1>' + esc(headline) + '</h1><p>' + esc(sub) + '</p></div>' +
          '<div class="hero-actions">' +
            '<button class="btn" data-act="check-all">' + ICONS.refresh + '<span>Check all</span></button>' +
            '<button class="btn primary" data-act="open-pair">' + ICONS.plus + '<span>Link laptop</span></button>' +
          '</div>' +
        '</div>' +
        '<div class="fleet-grid">' + cards + '</div>' +
        movesPanelHtml(12, false);
      return;
    }

    if (state.view === "screens") {
      var online = nodes.filter(nodeOnline);
      el.innerHTML =
        '<div class="hero">' +
          '<div><h1>Live screens</h1><p>Pick any online laptop to watch safely or take control.</p></div>' +
          '<div class="hero-actions"><button class="btn" data-act="check-all">' + ICONS.refresh + '<span>Check all</span></button></div>' +
        '</div>' +
        '<div class="fleet-grid">' +
          (online.length === 0
            ? '<div class="empty-card">' + ICONS.monitor + '<h3>No screens awake right now</h3><p>Check again once a laptop wakes up.</p></div>'
            : online.map(function(n) { return laptopCardHtml(n, true); }).join("")) +
        '</div>';
      return;
    }

    if (state.view === "moves") {
      el.innerHTML =
        '<div class="hero">' +
          '<div><h1>Recent moves</h1><p>Full live feed across every linked laptop.</p></div>' +
          '<div class="hero-actions"><button class="btn" data-act="check-all">' + ICONS.refresh + '<span>Refresh</span></button></div>' +
        '</div>' +
        movesPanelHtml(120, true);
      var sIn = qs("moves-search-input");
      if (sIn) {
        sIn.addEventListener("input", function() {
          state.movesSearch = sIn.value;
          var pos = sIn.selectionStart;
          renderMainView();
          var again = qs("moves-search-input");
          if (again) { again.focus(); again.setSelectionRange(pos, pos); }
        });
      }
      return;
    }

    if (state.view === "laptops") {
      var nearby = discoveredList();
      el.innerHTML =
        '<div class="hero">' +
          '<div><h1>Laptops</h1><p>Everything linked to this hub, plus anything waiting nearby.</p></div>' +
          '<div class="hero-actions">' +
            '<button class="btn" data-act="check-all">' + ICONS.refresh + '<span>Check all</span></button>' +
            '<button class="btn primary" data-act="open-pair">' + ICONS.plus + '<span>Link laptop</span></button>' +
          '</div>' +
        '</div>' +
        '<section class="section-card">' +
          '<table class="inv-table"><thead><tr><th>Laptop</th><th>Status</th><th>Ping</th><th>System</th><th>Actions</th></tr></thead><tbody>' +
          (nodes.length === 0
            ? '<tr><td colspan="5" class="moves-empty">No laptops linked yet.</td></tr>'
            : nodes.map(function(n) {
                var id = nodeId(n);
                var on = nodeOnline(n);
                var lat = nodeLatency(n);
                return '<tr>' +
                  '<td><span style="display:inline-flex;align-items:center;gap:8px;font-weight:600;"><span class="dot ' + (on ? "" : "off") + '"></span>' + esc(id) + '</span></td>' +
                  '<td class="muted">' + (on ? "Online" : "Asleep") + '</td>' +
                  '<td class="mono muted tabnum">' + (on && lat !== null ? esc(lat) + " ms" : "—") + '</td>' +
                  '<td class="muted">' + esc(n.os || "—") + (n.version ? ' · ' + esc(n.version) : '') + '</td>' +
                  '<td><div style="display:flex;gap:6px;">' +
                    '<button class="btn xs ' + (on ? 'primary' : '') + '" data-act="open-live" data-id="' + esc(id) + '">See screen</button>' +
                    '<button class="btn xs" data-act="open-shell" data-id="' + esc(id) + '">Shell</button>' +
                  '</div></td>' +
                '</tr>';
              }).join("")) +
          '</tbody></table>' +
        '</section>' +
        (nearby.length > 0
          ? '<section class="section-card"><div class="section-head"><div class="section-title"><h2>Waiting nearby</h2><span>Online laptops you can link in one click</span></div></div>' +
            '<div class="moves-list">' + nearby.map(function(d) {
              return '<div class="move-row" style="grid-template-columns:20px minmax(0,1fr) auto;">' +
                '<span class="dot"></span>' +
                '<div><div style="font-weight:600;">' + esc(discName(d)) + '</div><div class="subtle" style="font-size:12px;">' + esc(discAddr(d)) + '</div></div>' +
                '<button class="btn primary sm" data-act="open-pair" data-name="' + esc(d.id || discName(d)) + '" data-addr="' + esc(discAddr(d)) + '">Link it</button>' +
              '</div>';
            }).join("") + '</div></section>'
          : '');
    }
  }

  /* -------------------------------------------------------
     RENDER: LIVE INSPECTOR
     ------------------------------------------------------- */
  function updateInspector() {
    var body = qs("insp-body");
    if (!body || state.view !== "live" || !state.activeNodeId) return;
    var id = state.activeNodeId;
    var n = findNode(id);
    var tab = state.inspectorTab;

    Array.prototype.forEach.call(qs("insp-tabs").querySelectorAll("button"), function(b) {
      b.classList.toggle("active", b.getAttribute("data-tab") === tab);
    });

    if (tab === "now") {
      var jobs = n ? nodeJobs(n).filter(isRunningJob) : [];
      var m = n ? nodeMetrics(n) : {};
      var lat = n ? nodeLatency(n) : null;
      body.innerHTML =
        '<div>' +
          '<div class="insp-section-title"><span>Running right now</span><span class="tabnum">' + jobs.length + '</span></div>' +
          (jobs.length === 0
            ? '<div class="job-card"><div class="sub">Nothing running right now — just chilling.</div></div>'
            : jobs.map(function(j) {
                var jid = jobId(j);
                return '<div class="job-card" style="margin-bottom:8px;">' +
                  '<div class="top"><div class="name">' + esc(jobLabel(j)) + '</div><span class="sub">' + esc(relTime(j.started_at || j.created_at)) + '</span></div>' +
                  '<div class="sub">' + esc(j.caller ? ("by " + j.caller) : "by agent") + '</div>' +
                  '<div class="btns">' +
                    '<button class="btn xs" data-act="show-logs" data-id="' + esc(id) + '" data-job="' + esc(jid) + '">See logs</button>' +
                    '<button class="btn primary xs" data-act="stop-job" data-id="' + esc(id) + '" data-job="' + esc(jid) + '">Stop it</button>' +
                  '</div>' +
                '</div>';
              }).join("")) +
        '</div>' +
        '<div>' +
          '<div class="insp-section-title"><span>How it\'s doing</span></div>' +
          '<div class="kv-list">' +
            '<div class="kv-row"><span class="k">Processor</span><span class="v">' + (m.cpu !== null && m.cpu !== undefined ? esc(m.cpu) + '%' : '—') + '</span></div>' +
            '<div class="kv-row"><span class="k">Memory</span><span class="v">' + (m.mem !== null && m.mem !== undefined ? esc(m.mem) + '%' : '—') + '</span></div>' +
            '<div class="kv-row"><span class="k">Graphics</span><span class="v">' + (m.gpu !== null && m.gpu !== undefined ? esc(m.gpu) + '%' : '—') + '</span></div>' +
            '<div class="kv-row"><span class="k">Power</span><span class="v">' + esc(m.power || 'Normal') + '</span></div>' +
            '<div class="kv-row"><span class="k">Sleep lock</span><span class="v">' + esc(m.sleepLock || 'Kept awake') + '</span></div>' +
            '<div class="kv-row"><span class="k">Connection</span><span class="v">' + (lat !== null ? esc(lat) + ' ms · direct' : (n && nodeOnline(n) ? 'Online' : 'Asleep')) + '</span></div>' +
          '</div>' +
        '</div>' +
        '<div class="safe-card">' +
          '<div class="t">' + ICONS.lock + '<span>Locked safe</span></div>' +
          '<div class="d">Power boost limit is locked. Other apps on this laptop stay untouched.</div>' +
        '</div>';
      return;
    }

    if (tab === "shell") {
      var hist = state.shellHistory[id] || [];
      var outText = hist.length === 0
        ? "Type a quick command below and hit Run."
        : hist.map(function(h) {
            return "$ " + h.cmd + "\n" + (h.out || "(no output)") + (h.ms ? "\n[" + h.ms + "ms]" : "");
          }).join("\n\n");
      body.innerHTML =
        '<div>' +
          '<div class="insp-section-title"><span>Quick picks</span></div>' +
          '<div class="chip-row">' +
            '<button class="chip-btn" data-act="quick-chip" data-cmd="whoami">whoami</button>' +
            '<button class="chip-btn" data-act="quick-chip" data-cmd="hostname">hostname</button>' +
            '<button class="chip-btn" data-act="quick-chip" data-cmd="ls -la">ls -la</button>' +
            '<button class="chip-btn" data-act="quick-chip" data-cmd="dir">dir</button>' +
          '</div>' +
        '</div>' +
        '<div class="term-log" id="shell-term-log">' + esc(outText) + '</div>';
      var tl = qs("shell-term-log");
      if (tl) tl.scrollTop = tl.scrollHeight;
      return;
    }

    if (tab === "files") {
      var curPath = state.filesPath[id] || ".";
      var entries = state.filesEntries[id];
      body.innerHTML =
        '<div>' +
          '<div class="path-bar">' +
            '<input id="files-path-in" type="text" value="' + esc(curPath) + '" aria-label="Folder path" />' +
            '<button class="btn xs" id="files-go-btn" type="button">Go</button>' +
          '</div>' +
          '<div class="mini-list">' +
            (!entries
              ? '<div class="sub muted" style="font-size:12px;">Loading folder…</div>'
              : entries.length === 0
                ? '<div class="sub muted" style="font-size:12px;">Empty folder.</div>'
                : entries.map(function(e) {
                    var isDir = !!e.is_dir || e.type === "dir" || e.kind === "directory";
                    var nm = String(e.name || e.path || "");
                    var full = curPath === "." ? nm : (curPath.replace(/[\\/]+$/, "") + "/" + nm);
                    return '<div class="mini-row clickable" data-act="' + (isDir ? "open-dir" : "preview-file") + '" data-path="' + esc(full) + '">' +
                      '<span class="l">' + (isDir ? ICONS.folder : ICONS.file) + '<span class="truncate">' + esc(nm) + '</span></span>' +
                      '<span class="mono subtle" style="font-size:11px;">' + (isDir ? "" : esc(e.size !== undefined ? formatBytes(e.size) : "")) + '</span>' +
                    '</div>';
                  }).join("")) +
          '</div>' +
        '</div>';
      var goBtn = qs("files-go-btn");
      var pIn = qs("files-path-in");
      if (goBtn && pIn) {
        goBtn.addEventListener("click", function() { loadFiles(id, pIn.value.trim() || "."); });
        pIn.addEventListener("keydown", function(ev) {
          if (ev.key === "Enter") { ev.preventDefault(); loadFiles(id, pIn.value.trim() || "."); }
        });
      }
      return;
    }

    if (tab === "apps") {
      var data = state.appsData[id];
      if (!data) {
        body.innerHTML = '<div class="muted" style="font-size:12px;">Checking open apps…</div>';
        return;
      }
      var wins = data.windows || [];
      var procs = data.procs || [];
      body.innerHTML =
        '<div>' +
          '<div class="insp-section-title"><span>Open windows</span><button class="btn xs ghost" data-act="reload-apps">Refresh</button></div>' +
          '<div class="mini-list">' +
            (wins.length === 0
              ? '<div class="muted" style="font-size:12px;">No open windows spotted.</div>'
              : wins.slice(0, 16).map(function(w) {
                  return '<div class="mini-row">' +
                    '<span class="l"><span class="truncate" title="' + esc(w.title || "") + '">' + esc(w.title || "Window") + '</span></span>' +
                    '<span class="r">' +
                      '<button class="btn xs" data-act="win-op" data-wid="' + esc(w.id) + '" data-op="focus">Focus</button>' +
                      '<button class="btn xs ghost" data-act="win-op" data-wid="' + esc(w.id) + '" data-op="close" title="Close">' + ICONS.x + '</button>' +
                    '</span>' +
                  '</div>';
                }).join("")) +
          '</div>' +
        '</div>' +
        '<div>' +
          '<div class="insp-section-title"><span>Top running apps</span></div>' +
          '<div class="mini-list">' +
            (procs.length === 0
              ? '<div class="muted" style="font-size:12px;">None listed.</div>'
              : procs.slice(0, 12).map(function(p) {
                  return '<div class="mini-row">' +
                    '<span class="l"><span class="truncate">' + esc(p.name || p.command || "app") + '</span></span>' +
                    '<span class="r"><button class="btn xs ghost" data-act="kill-proc" data-pid="' + esc(p.pid) + '">Stop</button></span>' +
                  '</div>';
                }).join("")) +
          '</div>' +
        '</div>';
    }
  }

  function formatBytes(b) {
    var n = Number(b) || 0;
    if (n < 1024) return n + "B";
    if (n < 1024 * 1024) return Math.round(n / 1024) + "K";
    return (n / (1024 * 1024)).toFixed(1) + "M";
  }

  async function loadFiles(id, path) {
    var target = path || state.filesPath[id] || ".";
    state.filesPath[id] = target;
    state.filesEntries[id] = null;
    updateInspector();
    try {
      var res = unwrapToolResult(await nodeAction(id, "remote_file_stat", { path: target, max_entries: 120 }));
      var entries = Array.isArray(res) ? res : (res && Array.isArray(res.entries) ? res.entries : []);
      state.filesEntries[id] = entries;
    } catch (e) {
      state.filesEntries[id] = [];
      showToast(e.message || "Couldn't open folder");
    }
    updateInspector();
  }

  async function previewFile(id, path) {
    try {
      var res = unwrapToolResult(await nodeAction(id, "remote_file_read", { path: path, limit_bytes: 32768 }));
      var text = (res && typeof res.content === "string") ? res.content : (res && res.text ? res.text : JSON.stringify(res, null, 2));
      openModal({ type: "logs", title: path, content: text });
    } catch (e) {
      showToast(e.message || "Couldn't open file");
    }
  }

  async function loadApps(id) {
    state.appsData[id] = null;
    updateInspector();
    var wins = [], procs = [];
    try {
      var wr = unwrapToolResult(await nodeAction(id, "list_windows", {}));
      wins = Array.isArray(wr) ? wr : (wr && Array.isArray(wr.windows) ? wr.windows : []);
    } catch (e) {}
    try {
      var pr = unwrapToolResult(await nodeAction(id, "process_list", { limit: 20 }));
      procs = Array.isArray(pr) ? pr : (pr && Array.isArray(pr.processes) ? pr.processes : []);
    } catch (e) {}
    state.appsData[id] = { windows: wins, procs: procs };
    updateInspector();
  }

  async function runQuickCmd(cmd) {
    if (!state.activeNodeId || !cmd.trim()) return;
    var id = state.activeNodeId;
    var clean = cmd.trim();
    state.inspectorTab = "shell";
    state.shellHistory[id] = state.shellHistory[id] || [];
    state.shellHistory[id].push({ cmd: clean, out: "Running…", ok: true, ms: 0 });
    updateInspector();
    var t0 = Date.now();
    try {
      var res = unwrapToolResult(await nodeAction(id, "remote_exec", { command: clean, wait_seconds: 15 }));
      var out = "";
      if (res && typeof res === "object") {
        out = [res.stdout, res.stderr].filter(Boolean).join("\n") || res.output || (res.job_id ? ("Started task " + res.job_id) : "Done.");
      } else {
        out = String(res || "Done.");
      }
      state.shellHistory[id][state.shellHistory[id].length - 1] = {
        cmd: clean, out: out, ok: true, ms: Date.now() - t0
      };
    } catch (e) {
      state.shellHistory[id][state.shellHistory[id].length - 1] = {
        cmd: clean, out: e.message || "Command didn't run.", ok: false, ms: Date.now() - t0
      };
    }
    updateInspector();
  }

  /* -------------------------------------------------------
     MASTER RENDER
     ------------------------------------------------------- */
  function render() {
    updateThemeButtons();
    if (isPopover) {
      renderPopover();
      return;
    }
    renderHubChrome();
    var browse = qs("hub-browse-body");
    var live = qs("live-shell");
    var titlebar = qs("main-titlebar");
    if (state.view === "live") {
      titlebar.classList.add("hidden");
      browse.classList.add("hidden");
      live.classList.remove("hidden");
      var n = findNode(state.activeNodeId);
      qs("live-name").textContent = state.activeNodeId || "laptop";
      qs("live-dot").className = "dot " + (n && nodeOnline(n) ? "" : "off");
      updateLiveMeta();
      setControlMode(state.controlMode);
      updateInspector();
    } else {
      titlebar.classList.remove("hidden");
      browse.classList.remove("hidden");
      live.classList.add("hidden");
      renderSidebar();
      renderMainView();
    }
  }

  /* -------------------------------------------------------
     MODALS (REPAIR, LINK LAPTOP, LOGS, PASTE, ⌘K)
     ------------------------------------------------------- */
  function closeModal() {
    var root = qs("modal-root");
    // Ensure any secret field is wiped cleanly before tearing down DOM.
    var sec = qs("pair-secret-in");
    if (sec) sec.value = "";
    state.modal = null;
    root.classList.add("hidden");
    root.innerHTML = "";
  }

  function openModal(m) {
    state.modal = m;
    renderModal();
  }

  function openRepairModal() {
    var stages = [
      { id: "line", label: "Waking up the private line", status: "running", detail: "Checking connection…" },
      { id: "restart", label: "Restarting antico cleanly", status: "pending", detail: "" },
      { id: "links", label: "Checking your private links", status: "pending", detail: "" },
      { id: "verify", label: "Double-checking every laptop", status: "pending", detail: "" }
    ];
    openModal({ type: "repair", done: false, ok: null, progress: 22, stages: stages, summary: "" });
    apiPost("/api/repair", {}).then(function(res) {
      var mapped = (res && Array.isArray(res.stages) && res.stages.length)
        ? res.stages.map(function(s, i) {
            return {
              id: s.id || String(i),
              label: humanStageLabel(s.id, s.label),
              status: s.status || (s.ok ? "done" : "failed"),
              detail: s.detail || ""
            };
          })
        : stages.map(function(s) { return { id: s.id, label: s.label, status: "done", detail: "done" }; });
      var allOk = res && res.ok !== false;
      state.modal = {
        type: "repair",
        done: true,
        ok: allOk,
        progress: 100,
        stages: mapped,
        summary: allOk ? "Yo, all back online" : (res && res.summary ? String(res.summary) : "Some checks need a second look.")
      };
      renderModal();
      apiPost("/api/check-all", {}).then(applyFleet).catch(function() {});
    }).catch(function(err) {
      state.modal = {
        type: "repair",
        done: true,
        ok: false,
        progress: 100,
        stages: stages.map(function(s, i) {
          return { id: s.id, label: s.label, status: i === 0 ? "failed" : "pending", detail: i === 0 ? (err.message || "Couldn't reconnect.") : "" };
        }),
        summary: err.message || "Couldn't finish reconnecting."
      };
      renderModal();
    });
  }

  function humanStageLabel(id, fallback) {
    var k = String(id || "").toLowerCase();
    if (k.indexOf("line") >= 0 || k.indexOf("tail") >= 0 || k === "1") return "Waking up the private line";
    if (k.indexOf("restart") >= 0 || k === "2") return "Restarting antico cleanly";
    if (k.indexOf("serve") >= 0 || k.indexOf("link") >= 0 || k === "3") return "Checking your private links";
    if (k.indexOf("health") >= 0 || k.indexOf("fleet") >= 0 || k.indexOf("check") >= 0 || k === "4") return "Double-checking every laptop";
    return String(fallback || "Checking…").replace(/Tailscale/gi, "private line").replace(/daemon/gi, "antico");
  }

  function openPairModal(name, addr) {
    openModal({ type: "pair", name: name || "", addr: addr || "", error: "", busy: false });
  }

  function cmdkItems() {
    var items = [];
    (state.fleet.nodes || []).forEach(function(n) {
      var id = nodeId(n);
      items.push({ label: "See " + id + " screen", tag: nodeOnline(n) ? "online" : "asleep", icon: ICONS.monitor, run: function() { openLive(id, "now"); } });
      items.push({ label: "Open " + id + " shell", tag: "shell", icon: ICONS.terminal, run: function() { openLive(id, "shell"); } });
    });
    items.push({ label: "Check all laptops", tag: "refresh", icon: ICONS.refresh, run: function() { triggerCheckAll(); } });
    items.push({ label: "Fix & reconnect", tag: "repair", icon: ICONS.refresh, run: function() { openRepairModal(); } });
    items.push({ label: "Link a new laptop", tag: "add", icon: ICONS.plus, run: function() { openPairModal("", ""); } });
    items.push({ label: currentTheme() === "dark" ? "Switch to light mode" : "Switch to dark mode", tag: "theme", icon: currentTheme() === "dark" ? ICONS.sun : ICONS.moon, run: function() { toggleTheme(); } });
    if (!isPopover) {
      items.push({ label: "Go to Overview", tag: "view", icon: ICONS.grid, run: function() { setView("overview"); } });
      items.push({ label: "Go to Recent moves", tag: "view", icon: ICONS.activity, run: function() { setView("moves"); } });
      items.push({ label: "Go to Laptops", tag: "view", icon: ICONS.laptop, run: function() { setView("laptops"); } });
    }
    var q = state.cmdkQuery.trim().toLowerCase();
    if (!q) return items;
    return items.filter(function(it) {
      return (it.label + " " + it.tag).toLowerCase().indexOf(q) !== -1;
    });
  }

  function renderModal() {
    var root = qs("modal-root");
    var m = state.modal;
    if (!m) {
      root.classList.add("hidden");
      root.innerHTML = "";
      return;
    }
    root.classList.remove("hidden");

    if (m.type === "cmdk") {
      var list = cmdkItems();
      if (state.cmdkIdx >= list.length) state.cmdkIdx = 0;
      root.innerHTML =
        '<div class="cmdk-box" role="dialog" aria-label="Quick jump">' +
          '<div class="cmdk-input-wrap">' + ICONS.search +
            '<input id="cmdk-input" type="text" value="' + esc(state.cmdkQuery) + '" placeholder="Jump to a laptop or run stuff…" autocomplete="off" />' +
            '<span class="kbd">Esc</span>' +
          '</div>' +
          '<div class="cmdk-list">' +
            (list.length === 0
              ? '<div class="moves-empty">Nothing matches that.</div>'
              : list.map(function(it, idx) {
                  return '<button class="cmdk-item ' + (idx === state.cmdkIdx ? "active" : "") + '" data-cmdk-idx="' + idx + '">' +
                    '<span class="left">' + it.icon + '<span>' + esc(it.label) + '</span></span>' +
                    '<span class="tag">' + esc(it.tag) + '</span>' +
                  '</button>';
                }).join("")) +
          '</div>' +
        '</div>';
      var ci = qs("cmdk-input");
      if (ci) {
        ci.focus();
        ci.setSelectionRange(ci.value.length, ci.value.length);
        ci.addEventListener("input", function() {
          state.cmdkQuery = ci.value;
          state.cmdkIdx = 0;
          renderModal();
        });
        ci.addEventListener("keydown", function(ev) {
          var items = cmdkItems();
          if (ev.key === "ArrowDown") {
            ev.preventDefault();
            state.cmdkIdx = items.length ? (state.cmdkIdx + 1) % items.length : 0;
            renderModal();
          } else if (ev.key === "ArrowUp") {
            ev.preventDefault();
            state.cmdkIdx = items.length ? (state.cmdkIdx - 1 + items.length) % items.length : 0;
            renderModal();
          } else if (ev.key === "Enter" && items[state.cmdkIdx]) {
            ev.preventDefault();
            var fn = items[state.cmdkIdx].run;
            closeModal();
            fn();
          }
        });
      }
      return;
    }

    if (m.type === "repair") {
      var stagesHtml = m.stages.map(function(s) {
        var icon = s.status === "done" || s.status === "ok" ? ICONS.check
          : s.status === "failed" || s.status === "error" ? ICONS.alert
          : s.status === "running" ? '<span class="dot pulse"></span>'
          : ICONS.circle;
        var stLbl = s.status === "done" || s.status === "ok" ? "done"
          : s.status === "failed" || s.status === "error" ? "check"
          : s.status === "running" ? "now…" : "next";
        return '<div class="stage-item">' +
          '<div class="left"><span style="margin-top:2px;color:var(--ink);">' + icon + '</span>' +
          '<div><div class="lbl">' + esc(s.label) + '</div>' +
          (s.detail ? '<div class="det">' + esc(s.detail) + '</div>' : '') + '</div></div>' +
          '<span class="st">' + esc(stLbl) + '</span>' +
        '</div>';
      }).join("");
      root.innerHTML =
        '<div class="modal">' +
          '<div class="modal-head"><h3>Fix &amp; reconnect</h3><button class="btn ghost icon sm" data-act="close-modal" aria-label="Close">' + ICONS.x + '</button></div>' +
          '<div class="modal-body">' +
            '<div class="repair-hero">' +
              brandMark(44) +
              '<h4>' + esc(m.done ? (m.ok ? "Yo, all back online" : "Almost there") : "Giving everything a fresh kick") + '</h4>' +
              '<p>' + esc(m.done ? (m.ok ? "Your laptops and private line are humming again." : m.summary) : "Hang tight bro, reconnecting your laptops and private line.") + '</p>' +
            '</div>' +
            '<div class="bar-track"><div class="bar-fill" style="width:' + esc(m.progress) + '%"></div></div>' +
            '<div class="stage-list">' + stagesHtml + '</div>' +
          '</div>' +
          '<div class="modal-foot">' +
            (m.done
              ? (m.ok ? '' : '<button class="btn" data-act="open-repair">Try again</button>') + '<button class="btn primary" data-act="close-modal">Done</button>'
              : '<button class="btn" data-act="close-modal">Hide</button>') +
          '</div>' +
        '</div>';
      return;
    }

    if (m.type === "pair") {
      root.innerHTML =
        '<form class="modal" id="pair-form" autocomplete="off">' +
          '<div class="modal-head"><h3>Link a laptop</h3><button type="button" class="btn ghost icon sm" data-act="close-modal" aria-label="Close">' + ICONS.x + '</button></div>' +
          '<div class="modal-body">' +
            (m.error ? '<div class="form-err">' + esc(m.error) + '</div>' : '') +
            '<div class="field">' +
              '<label for="pair-name-in">Laptop name</label>' +
              '<input id="pair-name-in" type="text" value="' + esc(m.name) + '" placeholder="spain-1" required />' +
              '<span class="hint">Lowercase letters, numbers, and dashes only.</span>' +
            '</div>' +
            '<div class="field">' +
              '<label for="pair-addr-in">Link address</label>' +
              '<input id="pair-addr-in" type="text" value="' + esc(m.addr) + '" placeholder="spain-1.your-private-line" required />' +
            '</div>' +
            '<div class="field">' +
              '<label for="pair-secret-in">Secret code</label>' +
              '<input id="pair-secret-in" type="password" value="" placeholder="Paste the secret code once" autocomplete="off" required />' +
              '<span class="hint">Stored locked away on your machine — never saved in this window.</span>' +
            '</div>' +
          '</div>' +
          '<div class="modal-foot">' +
            '<button type="button" class="btn" data-act="close-modal">Cancel</button>' +
            '<button type="submit" class="btn primary" ' + (m.busy ? "disabled" : "") + '>' + (m.busy ? "Linking…" : "Link laptop") + '</button>' +
          '</div>' +
        '</form>';
      var pForm = qs("pair-form");
      if (pForm) {
        pForm.addEventListener("submit", function(ev) {
          ev.preventDefault();
          var nm = qs("pair-name-in").value.trim().toLowerCase();
          var addr = qs("pair-addr-in").value.trim();
          var secEl = qs("pair-secret-in");
          var secret = secEl.value.trim();
          // Immediately clear the secret input from the DOM.
          secEl.value = "";
          if (!/^[a-z0-9-]+$/.test(nm)) {
            state.modal.error = "Stick to lowercase letters, numbers, and dashes for the laptop name.";
            state.modal.name = nm; state.modal.addr = addr;
            renderModal();
            return;
          }
          if (!addr || !secret) {
            state.modal.error = "Fill in all three boxes first.";
            state.modal.name = nm; state.modal.addr = addr;
            renderModal();
            return;
          }
          state.modal.busy = true;
          state.modal.error = "";
          state.modal.name = nm;
          state.modal.addr = addr;
          renderModal();
          apiPost("/api/fleet/pair", { id: nm, peer_url: addr, token: secret })
            .then(function() {
              secret = "";
              closeModal();
              showToast("Linked " + nm);
              loadFleet();
            })
            .catch(function(err) {
              secret = "";
              if (!state.modal) return;
              state.modal.busy = false;
              state.modal.error = err.message || "Couldn't link that laptop right now.";
              renderModal();
            });
        });
      }
      var firstIn = m.name ? qs("pair-secret-in") : qs("pair-name-in");
      if (firstIn) firstIn.focus();
      return;
    }

    if (m.type === "logs") {
      root.innerHTML =
        '<div class="modal wide">' +
          '<div class="modal-head"><h3 class="truncate">' + esc(m.title || "Task logs") + '</h3><button class="btn ghost icon sm" data-act="close-modal" aria-label="Close">' + ICONS.x + '</button></div>' +
          '<div class="modal-body">' +
            '<div class="term-log" style="max-height:420px;">' + esc(m.content || "No output yet.") + '</div>' +
          '</div>' +
          '<div class="modal-foot"><button class="btn primary" data-act="close-modal">Close</button></div>' +
        '</div>';
      return;
    }

    if (m.type === "snapshot") {
      var snapUrl = m.url || "";
      var snapName = (m.nodeId || "laptop") + "-snap.jpg";
      root.innerHTML =
        '<div class="modal wide" style="max-width:960px;">' +
          '<div class="modal-head">' +
            '<h3 class="truncate">Snapshot · ' + esc(m.nodeId || "laptop") + '</h3>' +
            '<button class="btn ghost icon sm" data-act="close-modal" aria-label="Close">' + ICONS.x + '</button>' +
          '</div>' +
          '<div class="modal-body" style="padding:12px;">' +
            '<div style="background:var(--bg);border:1px solid var(--border);border-radius:10px;overflow:hidden;display:flex;align-items:center;justify-content:center;min-height:240px;">' +
              '<img id="snap-modal-img" src="' + esc(snapUrl) + '" alt="Snapshot of ' + esc(m.nodeId || "laptop") + '" style="max-width:100%;max-height:66vh;display:block;object-fit:contain;" />' +
            '</div>' +
          '</div>' +
          '<div class="modal-foot">' +
            '<button type="button" class="btn" id="snap-refresh-btn">' + ICONS.refresh + '<span>Refresh</span></button>' +
            '<a class="btn" id="snap-save-link" href="' + esc(snapUrl) + '" download="' + esc(snapName) + '">Save image</a>' +
            '<button type="button" class="btn primary" data-act="close-modal">Back</button>' +
          '</div>' +
        '</div>';
      var rBtn = qs("snap-refresh-btn");
      if (rBtn) rBtn.addEventListener("click", function() {
        var fresh = "/api/nodes/" + encodeURIComponent(m.nodeId) + "/screen?monitor_id=" + encodeURIComponent(String(m.monitorId || 0)) + "&t=" + Date.now();
        m.url = fresh;
        var imgEl = qs("snap-modal-img");
        if (imgEl) imgEl.src = fresh;
        var dl = qs("snap-save-link");
        if (dl) dl.href = fresh;
      });
      return;
    }

    if (m.type === "paste") {
      root.innerHTML =
        '<form class="modal" id="paste-form">' +
          '<div class="modal-head"><h3>Paste text to ' + esc(state.activeNodeId || "laptop") + '</h3><button type="button" class="btn ghost icon sm" data-act="close-modal" aria-label="Close">' + ICONS.x + '</button></div>' +
          '<div class="modal-body">' +
            '<div class="field"><label for="paste-ta">Text to send</label><textarea id="paste-ta" placeholder="Paste something here…"></textarea></div>' +
          '</div>' +
          '<div class="modal-foot">' +
            '<button type="button" class="btn" id="paste-clip-btn">Copy to clipboard</button>' +
            '<button type="submit" class="btn primary">Type it live</button>' +
          '</div>' +
        '</form>';
      var ta = qs("paste-ta");
      if (ta) ta.focus();
      qs("paste-clip-btn").addEventListener("click", function() {
        var txt = ta.value;
        if (!txt || !state.activeNodeId) return;
        nodeAction(state.activeNodeId, "clipboard_set", { text: txt })
          .then(function() { closeModal(); showToast("Sent to clipboard"); })
          .catch(function(e) { showToast(e.message || "Couldn't copy text"); });
      });
      qs("paste-form").addEventListener("submit", function(ev) {
        ev.preventDefault();
        var txt = ta.value;
        if (!txt || !state.activeNodeId) return;
        nodeAction(state.activeNodeId, "keyboard_action", { action: "type", text: txt })
          .then(function() { closeModal(); showToast("Typed text"); })
          .catch(function(e) { showToast(e.message || "Couldn't type text"); });
      });
    }
  }

  /* -------------------------------------------------------
     SHARED ACTIONS
     ------------------------------------------------------- */
  async function triggerCheckAll() {
    showToast("Checking all laptops…");
    try {
      var data = await apiPost("/api/check-all", {});
      applyFleet(data);
      showToast("All checked");
    } catch (e) {
      showToast(e.message || "Couldn't check right now");
    }
  }

  async function stopJob(id, jid) {
    if (!id || !jid) return;
    try {
      await nodeAction(id, "cancel_job", { job_id: jid });
      showToast("Stopped task");
      loadFleet();
    } catch (e) {
      showToast(e.message || "Couldn't stop task");
    }
  }

  async function showJobLogs(id, jid) {
    if (!id || !jid) return;
    openModal({ type: "logs", title: id + " · " + jid, content: "Loading logs…" });
    try {
      var res = unwrapToolResult(await nodeAction(id, "read_job_logs", { job_id: jid, tail: true, limit_bytes: 32768 }));
      var txt = "";
      if (res && typeof res === "object") {
        txt = res.content || res.logs || res.text || res.chunk || JSON.stringify(res, null, 2);
      } else {
        txt = String(res || "No logs yet.");
      }
      openModal({ type: "logs", title: id + " · " + jid, content: txt });
    } catch (e) {
      openModal({ type: "logs", title: id + " · " + jid, content: e.message || "Couldn't load logs." });
    }
  }

  /* -------------------------------------------------------
     EVENT DELEGATION
     ------------------------------------------------------- */
  document.addEventListener("click", function(ev) {
    var cmdkEl = ev.target.closest("[data-cmdk-idx]");
    if (cmdkEl) {
      var idx = Number(cmdkEl.getAttribute("data-cmdk-idx"));
      var items = cmdkItems();
      if (items[idx]) {
        var run = items[idx].run;
        closeModal();
        run();
      }
      return;
    }

    var navEl = ev.target.closest("[data-nav]");
    if (navEl) {
      setView(navEl.getAttribute("data-nav"));
      return;
    }

    var mfEl = ev.target.closest("[data-mfilter]");
    if (mfEl) {
      state.movesFilter = mfEl.getAttribute("data-mfilter");
      renderMainView();
      return;
    }

    var tabEl = ev.target.closest("#insp-tabs button[data-tab]");
    if (tabEl) {
      state.inspectorTab = tabEl.getAttribute("data-tab");
      updateInspector();
      if (state.activeNodeId) {
        if (state.inspectorTab === "files" && !state.filesEntries[state.activeNodeId]) loadFiles(state.activeNodeId);
        if (state.inspectorTab === "apps" && !state.appsData[state.activeNodeId]) loadApps(state.activeNodeId);
      }
      return;
    }

    var actEl = ev.target.closest("[data-act]");
    if (actEl) {
      var act = actEl.getAttribute("data-act");
      var id = actEl.getAttribute("data-id");
      if (act === "open-live") { openLive(id, "now"); }
      else if (act === "open-shell") { openLive(id, "shell"); }
      else if (act === "open-pair") { openPairModal(actEl.getAttribute("data-name") || "", actEl.getAttribute("data-addr") || ""); }
      else if (act === "open-repair") { openRepairModal(); }
      else if (act === "close-modal") { closeModal(); }
      else if (act === "check-all") { triggerCheckAll(); }
      else if (act === "stop-job") { stopJob(id, actEl.getAttribute("data-job")); }
      else if (act === "show-logs") { showJobLogs(id, actEl.getAttribute("data-job")); }
      else if (act === "retry-job") {
        var cmd = actEl.getAttribute("data-cmd");
        if (id && cmd) {
          nodeAction(id, "remote_exec", { command: cmd, wait_seconds: 5 })
            .then(function() { showToast("Retried on " + id); loadFleet(); })
            .catch(function(e) { showToast(e.message || "Couldn't retry"); });
        }
      }
      else if (act === "quick-chip") { runQuickCmd(actEl.getAttribute("data-cmd") || ""); }
      else if (act === "open-dir" && state.activeNodeId) { loadFiles(state.activeNodeId, actEl.getAttribute("data-path")); }
      else if (act === "preview-file" && state.activeNodeId) { previewFile(state.activeNodeId, actEl.getAttribute("data-path")); }
      else if (act === "reload-apps" && state.activeNodeId) { loadApps(state.activeNodeId); }
      else if (act === "win-op" && state.activeNodeId) {
        var wid = Number(actEl.getAttribute("data-wid"));
        var op = actEl.getAttribute("data-op");
        nodeAction(state.activeNodeId, "window_action", { id: wid, action: op })
          .then(function() { showToast(op === "close" ? "Closed window" : "Brought window forward"); loadApps(state.activeNodeId); })
          .catch(function(e) { showToast(e.message || "Couldn't change window"); });
      }
      else if (act === "kill-proc" && state.activeNodeId) {
        var pid = Number(actEl.getAttribute("data-pid"));
        nodeAction(state.activeNodeId, "process_kill", { pid: pid })
          .then(function() { showToast("Stopped app"); loadApps(state.activeNodeId); })
          .catch(function(e) { showToast(e.message || "Couldn't stop app"); });
      }
      return;
    }

    if (ev.target === qs("modal-root")) {
      closeModal();
    }
  });

  // Static button bindings
  qs("pop-theme-btn").addEventListener("click", toggleTheme);
  qs("hub-theme-btn").addEventListener("click", toggleTheme);
  qs("live-theme-btn").addEventListener("click", toggleTheme);
  qs("pop-expand-btn").addEventListener("click", function() { openFullHub(); });
  qs("pop-open-hub-btn").addEventListener("click", function() { openFullHub(); });
  qs("pop-repair-btn").addEventListener("click", openRepairModal);
  qs("hub-repair-btn").addEventListener("click", openRepairModal);
  qs("hub-home-btn").addEventListener("click", function() { setView("overview"); });
  qs("cmdk-trigger").addEventListener("click", function() {
    state.cmdkQuery = ""; state.cmdkIdx = 0; openModal({ type: "cmdk" });
  });
  qs("live-back-btn").addEventListener("click", function() { setView("overview"); });
  qs("mode-watch-btn").addEventListener("click", function() { setControlMode("watch"); });
  qs("mode-ctrl-btn").addEventListener("click", function() { setControlMode("control"); });
  qs("stage-retry-btn").addEventListener("click", function() { if (state.activeNodeId) startLiveStream(state.activeNodeId); });
  qs("live-snap-btn").addEventListener("click", function() {
    if (!state.activeNodeId) return;
    var mon = state.activeMonitorId || 0;
    var url = "/api/nodes/" + encodeURIComponent(state.activeNodeId) + "/screen?monitor_id=" + encodeURIComponent(String(mon)) + "&t=" + Date.now();
    openModal({ type: "snapshot", nodeId: state.activeNodeId, monitorId: mon, url: url });
  });
  qs("live-expand-btn").addEventListener("click", function() {
    var el = qs("live-shell");
    if (!document.fullscreenElement) {
      if (el.requestFullscreen) el.requestFullscreen().catch(function() {});
    } else if (document.exitFullscreen) {
      document.exitFullscreen().catch(function() {});
    }
  });
  qs("display-picker").addEventListener("change", function(ev) {
    state.activeMonitorId = Number(ev.target.value) || 0;
    updateLiveMeta();
    if (state.activeNodeId) startLiveStream(state.activeNodeId);
  });
  qs("paste-text-btn").addEventListener("click", function() {
    if (state.activeNodeId) openModal({ type: "paste" });
  });
  qs("alt-tab-btn").addEventListener("click", function() {
    if (!state.activeNodeId) return;
    nodeAction(state.activeNodeId, "keyboard_action", { action: "hotkey", keys: ["alt", "tab"] })
      .then(function() { showToast("Sent Alt+Tab"); })
      .catch(function(e) { showToast(e.message || "Couldn't send keys"); });
  });
  qs("quick-cmd-form").addEventListener("submit", function(ev) {
    ev.preventDefault();
    var inp = qs("quick-cmd-input");
    var val = inp.value;
    inp.value = "";
    runQuickCmd(val);
  });

  // Global keyboard shortcuts
  document.addEventListener("keydown", function(ev) {
    if ((ev.metaKey || ev.ctrlKey) && ev.key.toLowerCase() === "k") {
      ev.preventDefault();
      if (state.modal && state.modal.type === "cmdk") { closeModal(); return; }
      state.cmdkQuery = ""; state.cmdkIdx = 0; openModal({ type: "cmdk" });
      return;
    }
    if (ev.key === "Escape" && state.modal) {
      ev.preventDefault();
      closeModal();
    }
  });

  // Deep link support (#live:<id>:<tab>)
  function checkHash() {
    var h = (window.location.hash || "").replace(/^#/, "");
    if (!isPopover && h.indexOf("live:") === 0) {
      var parts = h.split(":");
      var id = decodeURIComponent(parts[1] || "");
      var tab = parts[2] || "now";
      if (id) openLive(id, tab);
    }
  }

  window.addEventListener("beforeunload", function() {
    stopLiveStream();
    stopPeekLoop();
    if (state._sse) { try { state._sse.close(); } catch (e) {} }
  });

  wireLiveCanvas();
  render();
  checkHash();
  loadFleet();
  connectEvents();
})();
</script>
</body>
</html>
"######;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hub_html_contains_core_markers() {
        let html = hub_html();
        for needle in [
            "antico",
            "mode=popover",
            "Watch only",
            "Take control",
            "Fix &amp; reconnect",
            "Recent moves",
            "Yo, everything's chill",
            "Laptop\\'s asleep",
            "Yo, all back online",
            "/api/fleet",
            "/api/events",
            "/api/nodes/",
            "/api/fleet/pair",
            "/api/check-all",
            "/api/repair",
            "function esc(",
        ] {
            assert!(html.contains(needle), "missing marker: {needle}");
        }
    }

    #[test]
    fn hub_html_has_no_external_urls() {
        let html = hub_html().to_ascii_lowercase();
        assert!(!html.contains("https://"), "must not contain https://");
        assert!(!html.contains("http://"), "must not contain http://");
    }

    #[test]
    fn hub_html_is_strictly_monochrome() {
        let html = hub_html();
        let bytes = html.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'#' {
                let start = i + 1;
                let mut end = start;
                while end < bytes.len() && bytes[end].is_ascii_hexdigit() {
                    end += 1;
                }
                let len = end - start;
                // Skip HTML entities like &#39;
                let is_entity = i > 0 && bytes[i - 1] == b'&';
                if !is_entity && (len == 3 || len == 6) {
                    let hex = &html[start..end];
                    if len == 6 {
                        let r = &hex[0..2];
                        let g = &hex[2..4];
                        let b = &hex[4..6];
                        assert!(
                            r.eq_ignore_ascii_case(g) && g.eq_ignore_ascii_case(b),
                            "non-monochrome hex color found: #{hex}"
                        );
                    } else if len == 3 {
                        let r = &hex[0..1];
                        let g = &hex[1..2];
                        let b = &hex[2..3];
                        assert!(
                            r.eq_ignore_ascii_case(g) && g.eq_ignore_ascii_case(b),
                            "non-monochrome short hex color found: #{hex}"
                        );
                    }
                }
                i = end.max(start);
            } else {
                i += 1;
            }
        }
    }

    #[test]
    fn hub_html_has_no_embedded_tokens_or_secrets() {
        let html = hub_html();
        assert!(!html.contains("Bearer "), "must not embed Bearer token");
        assert!(!html.contains("sk-"), "must not embed API keys");
        assert!(!html.contains("localStorage.setItem(\"token"), "must never store token");
        assert!(!html.contains("sessionStorage.setItem"), "must never store secrets in sessionStorage");
    }

    #[test]
    fn hub_html_static_visible_copy_has_no_banned_jargon() {
        // Strip <style> and <script> blocks and check static markup text & attributes.
        let mut s = hub_html().to_string();
        for tag in ["style", "script"] {
            while let Some(a) = s.find(&format!("<{tag}")) {
                if let Some(b_rel) = s[a..].find(&format!("</{tag}>")) {
                    let b = a + b_rel + tag.len() + 3;
                    s.replace_range(a..b, " ");
                } else {
                    break;
                }
            }
        }
        // Strip tags while preserving aria-label / placeholder / title attribute values.
        let mut visible = String::new();
        let mut in_tag = false;
        let mut tag_buf = String::new();
        for ch in s.chars() {
            if ch == '<' {
                in_tag = true;
                tag_buf.clear();
            } else if ch == '>' {
                in_tag = false;
                for attr in ["placeholder=\"", "title=\"", "aria-label=\""] {
                    if let Some(idx) = tag_buf.find(attr) {
                        let rest = &tag_buf[idx + attr.len()..];
                        if let Some(end) = rest.find('"') {
                            visible.push(' ');
                            visible.push_str(&rest[..end]);
                            visible.push(' ');
                        }
                    }
                }
            } else if in_tag {
                tag_buf.push(ch);
            } else {
                visible.push(ch);
            }
        }
        let lower = visible.to_ascii_lowercase();
        let words: Vec<&str> = lower
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '.')
            .filter(|w| !w.is_empty())
            .collect();
        for banned in [
            "tailscale",
            "daemon",
            "bearer token",
            "wireguard",
            "localhost",
            "127.0.0.1",
            "port 8765",
            "8765",
            "powershell",
            "sha-256",
            "csprng",
        ] {
            assert!(
                !lower.contains(banned),
                "banned jargon '{banned}' found in visible copy: {lower}"
            );
        }
        for banned_word in ["acl", "mcp", "json", "http", "https", "cli", "ssh"] {
            assert!(
                !words.contains(&banned_word),
                "banned jargon word '{banned_word}' found in visible copy: {lower}"
            );
        }
    }
}
