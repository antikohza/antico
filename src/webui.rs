//! Embedded zero-external-asset HTML5/JS live remote-control console.
//!
//! `GET /ui` serves strictly this static shell — no secrets, tokens, or host data
//! are embedded in the HTML. All telemetry and actions flow through authenticated
//! JSON-RPC 2.0 `POST /mcp` calls with `Authorization: Bearer <token>`.

/// Return the self-contained dark-mode operator dashboard HTML document.
pub fn dashboard_html() -> &'static str {
    DASHBOARD_HTML
}

const DASHBOARD_HTML: &str = r####"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="referrer" content="no-referrer">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src data: blob:; connect-src 'self'; base-uri 'none'; form-action 'none';">
<title>antico — Remote Operator Console</title>
<style>
  :root {
    --bg: #090c10;
    --surface: #0f141b;
    --surface-2: #151b24;
    --surface-3: #1c2430;
    --border: #252f3f;
    --border-hi: #36455c;
    --text: #e6edf3;
    --muted: #8b98a9;
    --dim: #5d697a;
    --accent: #38bdf8;
    --accent-dim: rgba(56, 189, 248, 0.14);
    --ok: #22c55e;
    --ok-dim: rgba(34, 197, 94, 0.14);
    --warn: #f59e0b;
    --warn-dim: rgba(245, 158, 11, 0.16);
    --err: #ef4444;
    --err-dim: rgba(239, 68, 68, 0.16);
    --mono: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, "Liberation Mono", "Courier New", monospace;
    --sans: system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, "Helvetica Neue", Arial, sans-serif;
  }

  * { box-sizing: border-box; }
  html, body {
    margin: 0;
    padding: 0;
    background: var(--bg);
    color: var(--text);
    font-family: var(--sans);
    font-size: 13px;
    line-height: 1.4;
    height: 100%;
  }

  body {
    display: flex;
    flex-direction: column;
    min-height: 100vh;
  }

  button, input, select, textarea {
    font-family: inherit;
    font-size: 12px;
    color: var(--text);
    background: var(--surface-2);
    border: 1px solid var(--border);
    border-radius: 5px;
    padding: 5px 9px;
    outline: none;
    transition: border-color 0.12s ease, background 0.12s ease;
  }
  button {
    cursor: pointer;
    user-select: none;
    white-space: nowrap;
  }
  button:hover:not(:disabled) {
    background: var(--surface-3);
    border-color: var(--border-hi);
  }
  button:disabled { opacity: 0.45; cursor: not-allowed; }
  input:focus, select:focus, textarea:focus { border-color: var(--accent); }
  button.primary {
    background: var(--accent-dim);
    border-color: var(--accent);
    color: var(--accent);
    font-weight: 600;
  }
  button.primary:hover:not(:disabled) { background: rgba(56, 189, 248, 0.24); }
  button.active {
    background: var(--ok-dim);
    border-color: var(--ok);
    color: var(--ok);
    font-weight: 600;
  }
  button.danger {
    border-color: rgba(239, 68, 68, 0.45);
    color: #fca5a5;
  }
  button.danger:hover:not(:disabled) {
    background: var(--err-dim);
    border-color: var(--err);
    color: #fecaca;
  }
  button.danger.armed {
    background: var(--err);
    border-color: var(--err);
    color: #fff;
    font-weight: 600;
  }
  button.sm { padding: 3px 7px; font-size: 11px; }

  .hidden { display: none !important; }
  .mono { font-family: var(--mono); }

  /* Header / Auth Bar */
  header.topbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 8px 12px;
    background: var(--surface);
    border-bottom: 1px solid var(--border);
    flex-wrap: wrap;
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 8px;
    font-weight: 700;
    letter-spacing: 0.02em;
    font-size: 14px;
  }
  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--dim);
    flex-shrink: 0;
  }
  .dot.online { background: var(--ok); box-shadow: 0 0 8px var(--ok); }
  .dot.connecting { background: var(--warn); }
  .dot.offline, .dot.unauth { background: var(--err); }

  .pill {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 2px 8px;
    border-radius: 999px;
    border: 1px solid var(--border);
    background: var(--surface-2);
    font-size: 11px;
    font-family: var(--mono);
    color: var(--muted);
  }
  .pill.ok { color: var(--ok); border-color: rgba(34, 197, 94, 0.4); background: var(--ok-dim); }
  .pill.warn { color: var(--warn); border-color: rgba(245, 158, 11, 0.4); background: var(--warn-dim); }
  .pill.err { color: #fca5a5; border-color: rgba(239, 68, 68, 0.4); background: var(--err-dim); }

  .topbar-right {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  /* Telemetry Strip */
  .telemetry {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 14px;
    align-items: center;
    padding: 7px 12px;
    background: #0c1016;
    border-bottom: 1px solid var(--border);
    font-size: 11.5px;
  }
  .metric {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
  }
  .metric .k {
    color: var(--dim);
    text-transform: uppercase;
    font-size: 10px;
    letter-spacing: 0.06em;
    font-weight: 600;
  }
  .metric .v {
    color: var(--text);
    font-family: var(--mono);
    font-size: 11.5px;
    white-space: nowrap;
  }
  .bar-wrap {
    width: 72px;
    height: 6px;
    background: var(--surface-3);
    border-radius: 3px;
    overflow: hidden;
    border: 1px solid var(--border);
  }
  .bar-fill {
    height: 100%;
    width: 0%;
    background: var(--ok);
    transition: width 0.25s ease, background 0.25s ease;
  }
  .bar-fill.warn { background: var(--warn); }
  .bar-fill.err { background: var(--err); }

  /* Alert Banner */
  .banner {
    padding: 6px 12px;
    font-size: 12px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    border-bottom: 1px solid var(--border);
  }
  .banner.err { background: var(--err-dim); color: #fecaca; border-color: rgba(239, 68, 68, 0.35); }
  .banner.warn { background: var(--warn-dim); color: #fde68a; border-color: rgba(245, 158, 11, 0.35); }
  .banner.ok { background: var(--ok-dim); color: #bbf7d0; border-color: rgba(34, 197, 94, 0.35); }

  /* Main Layout */
  main.workspace {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-height: 0;
  }

  .desktop-controls {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 7px 12px;
    background: var(--surface);
    border-bottom: 1px solid var(--border);
    flex-wrap: wrap;
  }
  .ctrl-group {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
  }
  .ctrl-label {
    color: var(--muted);
    font-size: 11px;
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }

  /* Live Canvas Stage */
  .desktop-grid {
    flex: 1;
    display: grid;
    grid-template-columns: minmax(0, 1fr) 290px;
    min-height: 360px;
  }
  @media (max-width: 980px) {
    .desktop-grid { grid-template-columns: 1fr; }
    aside.windows-pane {
      border-left: none !important;
      border-top: 1px solid var(--border);
      max-height: 240px;
    }
  }

  .stage-col {
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
    background: #05070a;
  }
  .canvas-stage {
    position: relative;
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    overflow: hidden;
    min-height: 300px;
    padding: 6px;
  }
  #screen-canvas {
    max-width: 100%;
    max-height: calc(100vh - 310px);
    width: auto;
    height: auto;
    display: block;
    background: #000;
    border: 1px solid var(--border);
    border-radius: 3px;
    cursor: crosshair;
    touch-action: none;
  }
  #screen-canvas.keys-active {
    border-color: var(--ok);
    box-shadow: 0 0 0 1px rgba(34, 197, 94, 0.35);
  }
  .canvas-empty {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 8px;
    color: var(--muted);
    pointer-events: none;
    text-align: center;
    padding: 16px;
  }
  .ripple {
    position: fixed;
    width: 22px;
    height: 22px;
    margin-left: -11px;
    margin-top: -11px;
    border: 2px solid var(--accent);
    border-radius: 50%;
    pointer-events: none;
    z-index: 50;
    opacity: 0.9;
    animation: ripple-out 0.35s ease-out forwards;
  }
  .ripple.right { border-color: var(--warn); }
  @keyframes ripple-out {
    from { transform: scale(0.4); opacity: 0.95; }
    to { transform: scale(1.8); opacity: 0; }
  }

  /* Input / Clipboard Bar */
  .input-bar {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 7px 10px;
    background: var(--surface);
    border-top: 1px solid var(--border);
  }
  .input-row {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
  }
  .input-row input[type="text"] {
    flex: 1;
    min-width: 180px;
  }
  .hotkey-strip {
    display: flex;
    align-items: center;
    gap: 4px;
    flex-wrap: wrap;
  }
  .hotkey-strip button {
    font-family: var(--mono);
    font-size: 11px;
    padding: 2px 6px;
  }

  /* Window Switcher Side Pane */
  aside.windows-pane {
    display: flex;
    flex-direction: column;
    background: var(--surface);
    border-left: 1px solid var(--border);
    min-height: 0;
  }
  .pane-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
    padding: 7px 10px;
    border-bottom: 1px solid var(--border);
    font-weight: 600;
    font-size: 11.5px;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--muted);
  }
  .pane-filter {
    padding: 6px 8px;
    border-bottom: 1px solid var(--border);
    display: flex;
    gap: 5px;
  }
  .pane-filter input { flex: 1; min-width: 0; }
  .win-list {
    flex: 1;
    overflow-y: auto;
    padding: 6px;
    display: flex;
    flex-direction: column;
    gap: 5px;
  }
  .win-item {
    border: 1px solid var(--border);
    background: var(--surface-2);
    border-radius: 5px;
    padding: 6px 7px;
    display: flex;
    flex-direction: column;
    gap: 5px;
  }
  .win-item.active {
    border-color: var(--accent);
    background: var(--accent-dim);
  }
  .win-title {
    font-size: 12px;
    font-weight: 500;
    color: var(--text);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    cursor: pointer;
  }
  .win-title:hover { color: var(--accent); }
  .win-meta {
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: 10.5px;
    font-family: var(--mono);
    color: var(--dim);
  }
  .win-actions {
    display: flex;
    gap: 4px;
    flex-wrap: wrap;
  }

  /* Bottom Drawers: Terminal & Processes */
  section.drawer-shell {
    background: var(--surface);
    border-top: 2px solid var(--border-hi);
    display: flex;
    flex-direction: column;
  }
  .drawer-tabs {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 0 10px;
    border-bottom: 1px solid var(--border);
    background: #0c1016;
  }
  .tab-list { display: flex; gap: 2px; }
  .tab-btn {
    border: none;
    border-bottom: 2px solid transparent;
    border-radius: 0;
    background: transparent;
    color: var(--muted);
    padding: 8px 12px;
    font-weight: 600;
    font-size: 12px;
  }
  .tab-btn:hover { background: var(--surface-2); color: var(--text); }
  .tab-btn.active {
    color: var(--accent);
    border-bottom-color: var(--accent);
    background: transparent;
  }
  .drawer-body {
    height: 270px;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }
  .drawer-body.collapsed { display: none; }

  /* Terminal */
  .term-toolbar {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 6px 10px;
    border-bottom: 1px solid var(--border);
    flex-wrap: wrap;
  }
  .term-toolbar input.cwd-in { width: 220px; max-width: 100%; font-family: var(--mono); }
  .ws-chips { display: flex; gap: 4px; flex-wrap: wrap; }
  .term-out {
    flex: 1;
    margin: 0;
    padding: 8px 10px;
    overflow-y: auto;
    background: #05070a;
    color: #d1fae5;
    font-family: var(--mono);
    font-size: 12px;
    white-space: pre-wrap;
    word-break: break-word;
  }
  .term-in-row {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 6px 10px;
    border-top: 1px solid var(--border);
    background: var(--surface);
  }
  .term-prompt {
    font-family: var(--mono);
    color: var(--accent);
    font-weight: 700;
  }
  .term-in-row input {
    flex: 1;
    font-family: var(--mono);
  }

  /* Process Table */
  .proc-toolbar {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 6px 10px;
    border-bottom: 1px solid var(--border);
    flex-wrap: wrap;
  }
  .proc-toolbar input { flex: 1; max-width: 280px; }
  .proc-scroll {
    flex: 1;
    overflow: auto;
  }
  table.proc-table {
    width: 100%;
    border-collapse: collapse;
    font-family: var(--mono);
    font-size: 11.5px;
  }
  table.proc-table th, table.proc-table td {
    padding: 5px 10px;
    border-bottom: 1px solid #1a222e;
    text-align: left;
  }
  table.proc-table th {
    position: sticky;
    top: 0;
    background: var(--surface-2);
    color: var(--muted);
    font-family: var(--sans);
    font-weight: 600;
    font-size: 11px;
    cursor: pointer;
    user-select: none;
    z-index: 1;
  }
  table.proc-table th:hover { color: var(--text); }
  table.proc-table tr:hover td { background: rgba(255, 255, 255, 0.025); }
  table.proc-table td.num, table.proc-table th.num { text-align: right; }

  /* Auth Overlay */
  .auth-overlay {
    position: fixed;
    inset: 0;
    background: rgba(5, 7, 10, 0.92);
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 16px;
    z-index: 100;
  }
  .auth-card {
    width: 100%;
    max-width: 400px;
    background: var(--surface);
    border: 1px solid var(--border-hi);
    border-radius: 8px;
    padding: 20px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .auth-card h1 {
    margin: 0;
    font-size: 17px;
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .auth-card p {
    margin: 0;
    color: var(--muted);
    font-size: 12px;
  }
  .auth-card input[type="password"] {
    width: 100%;
    padding: 8px 10px;
    font-family: var(--mono);
    font-size: 13px;
  }
  .auth-err {
    color: #fca5a5;
    font-size: 12px;
    background: var(--err-dim);
    border: 1px solid rgba(239, 68, 68, 0.35);
    border-radius: 5px;
    padding: 6px 8px;
  }
</style>
</head>
<body>

<header class="topbar">
  <div class="brand">
    <span class="dot" id="conn-dot"></span>
    <span>antico</span>
    <span class="pill" id="conn-badge">LOCKED</span>
    <span class="pill hidden" id="node-pill"></span>
  </div>
  <div class="topbar-right">
    <span class="mono" style="color:var(--dim);font-size:11px" id="last-sync"></span>
    <button id="btn-refresh-sys" class="sm" title="Refresh system status">Refresh</button>
    <button id="btn-lock" class="sm danger" title="Clear session token and lock console">Lock / Forget</button>
  </div>
</header>

<div class="telemetry" id="telemetry-bar">
  <div class="metric"><span class="k">Host</span><span class="v" id="t-host">—</span></div>
  <div class="metric"><span class="k">OS</span><span class="v" id="t-os">—</span></div>
  <div class="metric"><span class="k">Uptime</span><span class="v" id="t-uptime">—</span></div>
  <div class="metric"><span class="k">CPU</span><span class="v" id="t-cpu">—</span></div>
  <div class="metric">
    <span class="k">RAM</span>
    <div class="bar-wrap"><div class="bar-fill" id="t-ram-bar"></div></div>
    <span class="v" id="t-ram">—</span>
  </div>
  <div class="metric"><span class="k">Disk</span><span class="v" id="t-disk">—</span></div>
  <div class="metric"><span class="k">GPU</span><span class="v" id="t-gpu">—</span></div>
  <div class="metric"><span class="k">Power</span><span class="v" id="t-power">—</span></div>
</div>

<div class="banner err hidden" id="global-banner">
  <span id="global-banner-text"></span>
  <button class="sm" id="btn-dismiss-banner">Dismiss</button>
</div>

<main class="workspace">
  <div class="desktop-controls">
    <div class="ctrl-group">
      <label class="ctrl-label">FPS
        <select id="sel-fps">
          <option value="0">Paused</option>
          <option value="0.5">0.5 FPS</option>
          <option value="1" selected>1 FPS</option>
          <option value="2">2 FPS</option>
          <option value="4">4 FPS</option>
        </select>
      </label>
      <label class="ctrl-label">Quality
        <select id="sel-quality">
          <option value="50">50</option>
          <option value="65">65</option>
          <option value="75" selected>75</option>
          <option value="85">85</option>
          <option value="92">92</option>
        </select>
      </label>
      <label class="ctrl-label">Max
        <select id="sel-maxdim">
          <option value="1280" selected>1280</option>
          <option value="1920">1920</option>
        </select>
      </label>
      <label class="ctrl-label">Monitor
        <select id="sel-monitor">
          <option value="">Primary (auto)</option>
        </select>
      </label>
      <button id="btn-shot" class="sm primary">Capture Now</button>
    </div>
    <div class="ctrl-group">
      <span class="pill" id="frame-stats">—</span>
      <span class="pill" id="coord-stats">0, 0</span>
      <button id="btn-send-keys" class="sm" title="Toggle live keyboard forwarding to remote desktop">Send keys: OFF</button>
    </div>
  </div>

  <div class="desktop-grid">
    <div class="stage-col">
      <div class="canvas-stage" id="canvas-stage">
        <canvas id="screen-canvas" width="1280" height="720" tabindex="0"></canvas>
        <div class="canvas-empty" id="canvas-empty">
          <div style="font-size:14px;font-weight:600;color:var(--text)">No frame captured yet</div>
          <div style="font-size:12px">Unlock the console or click <strong>Capture Now</strong> to stream the live desktop.</div>
        </div>
      </div>

      <div class="input-bar">
        <div class="input-row">
          <input type="text" id="type-text-input" placeholder="Type Unicode text or paste clipboard payload…">
          <button id="btn-type-send" class="sm primary">Type text</button>
          <button id="btn-clip-pull" class="sm" title="Read remote clipboard">Pull Clipboard</button>
          <button id="btn-clip-push" class="sm" title="Write input text to remote clipboard">Push Clipboard</button>
        </div>
        <div class="hotkey-strip" id="hotkey-strip">
          <span style="font-size:10.5px;color:var(--dim);margin-right:3px;text-transform:uppercase">Keys</span>
          <button data-hotkey="ctrl,c">Ctrl+C</button>
          <button data-hotkey="ctrl,v">Ctrl+V</button>
          <button data-hotkey="ctrl,x">Ctrl+X</button>
          <button data-hotkey="ctrl,z">Ctrl+Z</button>
          <button data-hotkey="ctrl,a">Ctrl+A</button>
          <button data-hotkey="alt,tab">Alt+Tab</button>
          <button data-hotkey="alt,f4">Alt+F4</button>
          <button data-press="win">Win</button>
          <button data-press="escape">Esc</button>
          <button data-press="tab">Tab</button>
          <button data-press="enter">Enter</button>
          <button data-press="backspace">Bksp</button>
          <button data-press="delete">Del</button>
          <button data-press="up">↑</button>
          <button data-press="down">↓</button>
          <button data-press="left">←</button>
          <button data-press="right">→</button>
        </div>
      </div>
    </div>

    <aside class="windows-pane">
      <div class="pane-head">
        <span>Windows (<span id="win-count">0</span>)</span>
        <button id="btn-win-refresh" class="sm">Refresh</button>
      </div>
      <div class="pane-filter">
        <input type="text" id="win-filter" placeholder="Filter titles…">
      </div>
      <div class="win-list" id="win-list">
        <div style="color:var(--dim);font-size:11.5px;padding:8px">No windows loaded.</div>
      </div>
    </aside>
  </div>

  <section class="drawer-shell">
    <div class="drawer-tabs">
      <div class="tab-list">
        <button class="tab-btn active" data-tab="terminal">Quick Terminal</button>
        <button class="tab-btn" data-tab="processes">Process Manager</button>
      </div>
      <div style="display:flex;align-items:center;gap:6px">
        <span class="pill hidden" id="job-pill"></span>
        <button class="sm" id="btn-toggle-drawer">Hide</button>
      </div>
    </div>

    <div class="drawer-body" id="drawer-body">
      <!-- Terminal Tab -->
      <div id="tab-terminal" style="display:flex;flex-direction:column;height:100%;min-height:0">
        <div class="term-toolbar">
          <label class="ctrl-label">Shell
            <select id="term-shell">
              <option value="">default</option>
            </select>
          </label>
          <label class="ctrl-label">CWD
            <input type="text" id="term-cwd" class="cwd-in" placeholder="(default cwd)">
          </label>
          <div class="ws-chips" id="ws-chips"></div>
          <div style="margin-left:auto;display:flex;gap:5px">
            <button id="btn-term-cancel" class="sm danger hidden">Cancel Job</button>
            <button id="btn-term-clear" class="sm">Clear</button>
          </div>
        </div>
        <pre class="term-out" id="term-out"></pre>
        <div class="term-in-row">
          <span class="term-prompt">$</span>
          <input type="text" id="term-cmd" placeholder="Enter command… (Up/Down for history)" autocomplete="off">
          <button id="btn-term-run" class="primary">Run</button>
        </div>
      </div>

      <!-- Processes Tab -->
      <div id="tab-processes" class="hidden" style="display:flex;flex-direction:column;height:100%;min-height:0">
        <div class="proc-toolbar">
          <input type="text" id="proc-filter" placeholder="Filter process name…">
          <button id="btn-proc-refresh" class="sm primary">Refresh</button>
          <label class="ctrl-label"><input type="checkbox" id="proc-auto"> Auto (4s)</label>
          <span class="pill" id="proc-count">0 procs</span>
        </div>
        <div class="proc-scroll">
          <table class="proc-table">
            <thead>
              <tr>
                <th data-sort="pid" class="num" style="width:76px">PID</th>
                <th data-sort="name">Name</th>
                <th data-sort="cpu_percent" class="num" style="width:90px">CPU %</th>
                <th data-sort="memory_mb" class="num" style="width:110px">Memory MB</th>
                <th data-sort="status" style="width:96px">Status</th>
                <th style="width:90px">Action</th>
              </tr>
            </thead>
            <tbody id="proc-tbody"></tbody>
          </table>
        </div>
      </div>
    </div>
  </section>
</main>

<!-- Auth Unlock Overlay -->
<div class="auth-overlay hidden" id="auth-overlay">
  <form class="auth-card" id="auth-form" autocomplete="off">
    <h1><span class="dot" style="background:var(--accent)"></span> antico operator console</h1>
    <p>Enter the node Bearer token. It is stored only in <code>sessionStorage</code> for this tab and sent exclusively in <code>Authorization</code> headers to <code>POST /mcp</code>.</p>
    <input type="password" id="auth-token-input" placeholder="Bearer token…" autocomplete="off" spellcheck="false" required>
    <div class="auth-err hidden" id="auth-err"></div>
    <button type="submit" class="primary" id="auth-submit" style="padding:8px">Unlock Console</button>
  </form>
</div>

<script>
(() => {
  'use strict';

  const TOKEN_KEY = 'antico_bearer_token';
  const HIST_KEY = 'antico_cmd_history';

  const state = {
    token: '',
    locked: true,
    rpcId: 1,
    sessionGen: 0,
    sysTimer: null,
    shotTimer: null,
    procTimer: null,
    shotInFlight: false,
    sysInFlight: false,
    termInFlight: false,
    activeControllers: new Set(),
    pendingClickTimer: null,
    shotBounds: null,
    shellListKey: '',
    monitors: [],
    imgWidth: 1280,
    imgHeight: 720,
    hasFrame: false,
    sendKeys: false,
    windows: [],
    processes: [],
    procSort: { key: 'memory_mb', dir: 'desc' },
    activeTab: 'terminal',
    drawerOpen: true,
    activeJobId: null,
    cmdHistory: loadHistory(),
    histIdx: -1,
    pointerDown: null,
    lastScrollAt: 0,
    armedTimers: new Map(),
  };

  const $ = (id) => document.getElementById(id);
  const el = {
    connDot: $('conn-dot'),
    connBadge: $('conn-badge'),
    nodePill: $('node-pill'),
    lastSync: $('last-sync'),
    banner: $('global-banner'),
    bannerText: $('global-banner-text'),
    authOverlay: $('auth-overlay'),
    authForm: $('auth-form'),
    authInput: $('auth-token-input'),
    authErr: $('auth-err'),
    authSubmit: $('auth-submit'),
    canvas: $('screen-canvas'),
    canvasEmpty: $('canvas-empty'),
    frameStats: $('frame-stats'),
    coordStats: $('coord-stats'),
    selFps: $('sel-fps'),
    selQuality: $('sel-quality'),
    selMaxdim: $('sel-maxdim'),
    selMonitor: $('sel-monitor'),
    btnSendKeys: $('btn-send-keys'),
    typeInput: $('type-text-input'),
    winList: $('win-list'),
    winCount: $('win-count'),
    winFilter: $('win-filter'),
    termShell: $('term-shell'),
    termCwd: $('term-cwd'),
    wsChips: $('ws-chips'),
    termOut: $('term-out'),
    termCmd: $('term-cmd'),
    btnTermRun: $('btn-term-run'),
    btnTermCancel: $('btn-term-cancel'),
    jobPill: $('job-pill'),
    procFilter: $('proc-filter'),
    procAuto: $('proc-auto'),
    procCount: $('proc-count'),
    procTbody: $('proc-tbody'),
    drawerBody: $('drawer-body'),
    btnToggleDrawer: $('btn-toggle-drawer'),
  };
  const ctx = el.canvas.getContext('2d');

  // --- Safe Helpers ---
  function esc(v) {
    return String(v == null ? '' : v)
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;')
      .replace(/'/g, '&#39;');
  }

  function showBanner(msg, kind = 'err') {
    el.banner.className = 'banner ' + kind;
    el.bannerText.textContent = msg;
    el.banner.classList.remove('hidden');
  }
  function hideBanner() {
    el.banner.classList.add('hidden');
  }

  function setConnState(mode, label) {
    el.connDot.className = 'dot ' + mode;
    el.connBadge.textContent = label || mode.toUpperCase();
    el.connBadge.className = 'pill ' + (mode === 'online' ? 'ok' : mode === 'connecting' ? 'warn' : 'err');
  }

  function fmtUptime(secs) {
    const s = Math.max(0, Math.floor(Number(secs) || 0));
    const d = Math.floor(s / 86400);
    const h = Math.floor((s % 86400) / 3600);
    const m = Math.floor((s % 3600) / 60);
    if (d > 0) return `${d}d ${h}h ${m}m`;
    if (h > 0) return `${h}h ${m}m`;
    return `${m}m ${s % 60}s`;
  }

  function loadHistory() {
    try {
      const raw = sessionStorage.getItem(HIST_KEY);
      const arr = raw ? JSON.parse(raw) : [];
      return Array.isArray(arr) ? arr.slice(-50) : [];
    } catch { return []; }
  }
  function saveHistory() {
    try { sessionStorage.setItem(HIST_KEY, JSON.stringify(state.cmdHistory.slice(-50))); } catch {}
  }

  function extractTokenFromHash() {
    const h = window.location.hash || '';
    if (!h.startsWith('#')) return null;
    const raw = h.slice(1);
    const params = new URLSearchParams(raw.includes('=') ? raw : '');
    const tok = params.get('token');
    if (tok !== null) {
      // Immediately strip hash fragment so the bearer token never leaks in history/referers.
      try {
        history.replaceState(null, '', window.location.pathname + window.location.search);
      } catch {}
      return tok.trim() || null;
    }
    return null;
  }

  // --- JSON-RPC / MCP Transport ---
  async function callTool(name, args = {}, timeoutMs = 30000) {
    if (!state.token) {
      throw Object.assign(new Error('No bearer token configured'), { status: 401 });
    }
    const gen = state.sessionGen;
    const ctrl = new AbortController();
    state.activeControllers.add(ctrl);
    const timeoutId = setTimeout(() => ctrl.abort(), timeoutMs);
    let res;
    let rpc;
    try {
      res = await fetch('/mcp', {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
          'Authorization': 'Bearer ' + state.token,
        },
        signal: ctrl.signal,
        body: JSON.stringify({
          jsonrpc: '2.0',
          id: state.rpcId++,
          method: 'tools/call',
          params: { name, arguments: args },
        }),
      });

      if (res.status === 401 || res.status === 403) {
        let detail = `HTTP ${res.status}`;
        try {
          const j = await res.json();
          if (j && j.error) detail = `${detail}: ${j.error}`;
        } catch {}
        if (gen === state.sessionGen) {
          lockConsole(detail);
        }
        throw Object.assign(new Error(detail), { status: res.status });
      }

      if (!res.ok) {
        const txt = await res.text().catch(() => '');
        throw new Error(`HTTP ${res.status}${txt ? ': ' + txt.slice(0, 200) : ''}`);
      }

      rpc = await res.json();
    } catch (err) {
      if (err && err.name === 'AbortError') {
        const msg = gen !== state.sessionGen
          ? 'Request cancelled'
          : `Request timed out after ${Math.round(timeoutMs / 1000)}s`;
        throw Object.assign(new Error(msg), { aborted: true });
      }
      throw err;
    } finally {
      clearTimeout(timeoutId);
      state.activeControllers.delete(ctrl);
    }

    if (rpc.error) {
      throw new Error(rpc.error.message || JSON.stringify(rpc.error));
    }

    const result = rpc.result || {};
    const first = Array.isArray(result.content) ? result.content[0] : null;
    let payload = first && typeof first.text === 'string' ? first.text : null;
    if (payload !== null) {
      try { payload = JSON.parse(payload); } catch {}
    } else {
      payload = result;
    }

    if (result.isError) {
      const msg = (payload && payload.error) ? payload.error : (typeof payload === 'string' ? payload : JSON.stringify(payload));
      throw new Error(msg || `tool '${name}' failed`);
    }
    return payload;
  }

  // --- Auth & Session Lifecycle ---
  function stopTimers() {
    if (state.sysTimer) { clearInterval(state.sysTimer); state.sysTimer = null; }
    if (state.shotTimer) { clearInterval(state.shotTimer); state.shotTimer = null; }
    if (state.procTimer) { clearInterval(state.procTimer); state.procTimer = null; }
  }

  function lockConsole(reason) {
    state.sessionGen++;
    state.locked = true;
    state.token = '';
    for (const ctrl of state.activeControllers) {
      try { ctrl.abort(); } catch {}
    }
    state.activeControllers.clear();
    if (state.pendingClickTimer) {
      clearTimeout(state.pendingClickTimer);
      state.pendingClickTimer = null;
    }
    state.shotInFlight = false;
    state.sysInFlight = false;
    state.termInFlight = false;
    state.shotBounds = null;
    state.shellListKey = '';
    state.sendKeys = false;
    state.activeJobId = null;
    el.btnTermRun.disabled = false;
    updateSendKeysBtn();
    stopTimers();
    try { sessionStorage.removeItem(TOKEN_KEY); } catch {}

    ctx.clearRect(0, 0, el.canvas.width, el.canvas.height);
    state.hasFrame = false;
    el.canvasEmpty.classList.remove('hidden');
    el.nodePill.classList.add('hidden');
    el.winList.innerHTML = '<div style="color:var(--dim);font-size:11.5px;padding:8px">Locked.</div>';
    el.winCount.textContent = '0';
    el.procTbody.innerHTML = '';
    el.procCount.textContent = '0 procs';
    el.frameStats.textContent = '—';

    setConnState('unauth', 'LOCKED');
    el.authOverlay.classList.remove('hidden');
    if (reason) {
      el.authErr.textContent = reason;
      el.authErr.classList.remove('hidden');
    } else {
      el.authErr.classList.add('hidden');
    }
    el.authInput.value = '';
    setTimeout(() => el.authInput.focus(), 50);
  }

  async function unlockWithToken(tok) {
    const clean = (tok || '').trim();
    if (!clean) return;
    el.authErr.classList.add('hidden');
    el.authSubmit.disabled = true;
    el.authSubmit.textContent = 'Connecting…';
    setConnState('connecting', 'AUTH…');
    state.token = clean;
    try {
      const info = await callTool('peer_handshake', {});
      state.locked = false;
      try { sessionStorage.setItem(TOKEN_KEY, clean); } catch {}
      el.authOverlay.classList.add('hidden');
      hideBanner();
      renderHandshake(info);
      setConnState('online', 'ONLINE');
      startPolling();
      await Promise.allSettled([refreshMonitors(), refreshWindows(), captureFrame()]);
      if (state.activeTab === 'processes') refreshProcesses();
    } catch (e) {
      state.token = '';
      setConnState('offline', 'ERROR');
      el.authOverlay.classList.remove('hidden');
      el.authErr.textContent = e.message || 'Authentication failed';
      el.authErr.classList.remove('hidden');
    } finally {
      el.authSubmit.disabled = false;
      el.authSubmit.textContent = 'Unlock Console';
    }
  }

  function startPolling() {
    stopTimers();
    state.sysTimer = setInterval(() => {
      if (!state.locked && !document.hidden) refreshSystem();
    }, 5000);
    restartShotTimer();
    restartProcTimer();
  }

  function restartShotTimer() {
    if (state.shotTimer) { clearInterval(state.shotTimer); state.shotTimer = null; }
    const fps = parseFloat(el.selFps.value || '0');
    if (fps > 0 && !state.locked) {
      const ms = Math.max(200, Math.round(1000 / fps));
      state.shotTimer = setInterval(() => {
        if (!state.locked && !document.hidden) captureFrame();
      }, ms);
    }
  }

  function restartProcTimer() {
    if (state.procTimer) { clearInterval(state.procTimer); state.procTimer = null; }
    if (el.procAuto.checked && !state.locked) {
      state.procTimer = setInterval(() => {
        if (!state.locked && !document.hidden && state.activeTab === 'processes') {
          refreshProcesses();
        }
      }, 4000);
    }
  }

  // --- System Telemetry ---
  async function refreshSystem() {
    if (state.locked || state.sysInFlight) return;
    state.sysInFlight = true;
    const gen = state.sessionGen;
    try {
      const info = await callTool('peer_handshake', {}, 15000);
      if (gen !== state.sessionGen || state.locked) return;
      renderHandshake(info);
      setConnState('online', 'ONLINE');
      hideBanner();
    } catch (e) {
      if (gen !== state.sessionGen || state.locked) return;
      if (e.status === 401 || e.status === 403) return;
      setConnState('offline', 'OFFLINE');
      showBanner('Connection issue: ' + e.message, 'err');
    } finally {
      if (gen === state.sessionGen) state.sysInFlight = false;
    }
  }

  function renderHandshake(info) {
    if (!info || typeof info !== 'object') return;
    const sys = info.system || {};
    if (info.node_id) {
      el.nodePill.textContent = info.node_id;
      el.nodePill.classList.remove('hidden');
    }
    $('t-host').textContent = sys.hostname || '—';
    $('t-os').textContent = `${info.os || sys.os_name || '?'} / ${info.arch || sys.arch || '?'}`;
    $('t-uptime').textContent = sys.uptime_secs != null ? fmtUptime(sys.uptime_secs) : '—';
    $('t-cpu').textContent = sys.cpu_cores != null ? `${sys.cpu_cores} cores` : '—';

    const memTot = Number(sys.memory_total_mb) || 0;
    const memFree = Number(sys.memory_free_mb) || 0;
    if (memTot > 0) {
      const used = Math.max(0, memTot - memFree);
      const pct = Math.min(100, Math.round((used / memTot) * 100));
      const bar = $('t-ram-bar');
      bar.style.width = pct + '%';
      bar.className = 'bar-fill' + (pct >= 90 ? ' err' : pct >= 75 ? ' warn' : '');
      $('t-ram').textContent = `${(used / 1024).toFixed(1)}/${(memTot / 1024).toFixed(1)} GB (${pct}%)`;
    } else {
      $('t-ram').textContent = '—';
    }

    if (sys.disk_free_gb != null && sys.disk_total_gb != null) {
      $('t-disk').textContent = `${sys.disk_free_gb}/${sys.disk_total_gb} GB free`;
    } else {
      $('t-disk').textContent = '—';
    }

    if (sys.gpu_name) {
      const vram = (sys.vram_free_mb != null && sys.vram_total_mb != null)
        ? ` (${sys.vram_free_mb}/${sys.vram_total_mb} MB free)`
        : '';
      $('t-gpu').textContent = sys.gpu_name + vram;
    } else {
      $('t-gpu').textContent = sys.gpu_status || 'none';
    }

    if (sys.plugged_in === true) {
      $('t-power').textContent = 'AC' + (sys.battery_percent != null ? ` · ${sys.battery_percent}%` : '');
    } else if (sys.plugged_in === false) {
      $('t-power').textContent = 'BAT' + (sys.battery_percent != null ? ` · ${sys.battery_percent}%` : '');
    } else {
      $('t-power').textContent = sys.battery_percent != null ? `${sys.battery_percent}%` : '—';
    }

    // Populate shell selector only when the shell list actually changed
    if (Array.isArray(info.available_shells) && info.available_shells.length) {
      const nextKey = `${info.default_shell || 'auto'}\0${info.available_shells.join('\0')}`;
      if (nextKey !== state.shellListKey) {
        state.shellListKey = nextKey;
        const cur = el.termShell.value;
        const opts = ['<option value="">default (' + esc(info.default_shell || 'auto') + ')</option>'];
        for (const s of info.available_shells) {
          opts.push('<option value="' + esc(s) + '">' + esc(s) + '</option>');
        }
        el.termShell.innerHTML = opts.join('');
        if (cur && info.available_shells.includes(cur)) el.termShell.value = cur;
      }
    }

    // Populate workspace quick chips
    if (info.workspaces && typeof info.workspaces === 'object') {
      const entries = Object.entries(info.workspaces);
      el.wsChips.innerHTML = entries.map(([alias, path]) =>
        `<button class="sm" data-cwd="${esc(path)}" title="${esc(path)}">${esc(alias)}</button>`
      ).join('');
    }

    el.lastSync.textContent = new Date().toLocaleTimeString();
  }

  // --- Monitors & Remote Desktop Canvas ---
  async function refreshMonitors() {
    const gen = state.sessionGen;
    try {
      const res = await callTool('list_monitors', {});
      if (gen !== state.sessionGen || state.locked) return;
      const list = Array.isArray(res) ? res : (Array.isArray(res && res.monitors) ? res.monitors : []);
      state.monitors = list;
      const prev = el.selMonitor.value;
      const opts = ['<option value="">Primary (auto)</option>'];
      list.forEach((m, idx) => {
        const label = `${m.name || ('Monitor ' + (idx + 1))} (${m.width}x${m.height}${m.is_primary ? ' *' : ''})`;
        opts.push(`<option value="${esc(String(m.id != null ? m.id : idx))}">${esc(label)}</option>`);
      });
      el.selMonitor.innerHTML = opts.join('');
      if (prev && [...el.selMonitor.options].some(o => o.value === prev)) {
        el.selMonitor.value = prev;
      }
    } catch {
      // list_monitors optional if unavailable
    }
  }

  function getActiveMonitorBounds() {
    if (state.shotBounds && state.shotBounds.width > 0 && state.shotBounds.height > 0) {
      return state.shotBounds;
    }
    const sel = el.selMonitor.value;
    if (sel) {
      const m = state.monitors.find(x => String(x.id) === sel);
      if (m && m.width > 0 && m.height > 0) return m;
    }
    const primary = state.monitors.find(x => x.is_primary && x.width > 0 && x.height > 0);
    if (primary) return primary;
    if (state.monitors.length && state.monitors[0].width > 0 && state.monitors[0].height > 0) {
      return state.monitors[0];
    }
    return { x: 0, y: 0, width: state.imgWidth || 1280, height: state.imgHeight || 720 };
  }

  function clientToScreen(clientX, clientY) {
    const rect = el.canvas.getBoundingClientRect();
    if (!rect.width || !rect.height) return null;
    const nx = Math.max(0, Math.min(1, (clientX - rect.left) / rect.width));
    const ny = Math.max(0, Math.min(1, (clientY - rect.top) / rect.height));
    const mon = getActiveMonitorBounds();
    return {
      x: Math.round((mon.x || 0) + nx * (mon.width - 1)),
      y: Math.round((mon.y || 0) + ny * (mon.height - 1)),
    };
  }

  function spawnRipple(clientX, clientY, isRight) {
    const d = document.createElement('div');
    d.className = 'ripple' + (isRight ? ' right' : '');
    d.style.left = clientX + 'px';
    d.style.top = clientY + 'px';
    document.body.appendChild(d);
    setTimeout(() => d.remove(), 380);
  }

  async function captureFrame() {
    if (state.locked || state.shotInFlight) return;
    state.shotInFlight = true;
    const gen = state.sessionGen;
    const t0 = performance.now();
    try {
      const quality = parseInt(el.selQuality.value || '75', 10);
      const maxDim = parseInt(el.selMaxdim.value || '1280', 10);
      const args = {
        return_base64: true,
        format: 'jpeg',
        quality,
        max_dimension: maxDim,
      };
      const selMon = el.selMonitor.value;
      if (selMon !== '') {
        const mid = Number(selMon);
        if (Number.isFinite(mid)) args.monitor_id = mid;
      }
      const shot = await callTool('capture_screen', args);
      if (gen !== state.sessionGen || state.locked || !shot || !shot.base64) return;

      const img = new Image();
      const fmt = (shot.format || 'jpeg').toLowerCase() === 'png' ? 'png' : 'jpeg';
      await new Promise((resolve, reject) => {
        img.onload = resolve;
        img.onerror = () => reject(new Error('Failed to decode frame image'));
        img.src = `data:image/${fmt};base64,${shot.base64}`;
      });
      if (gen !== state.sessionGen || state.locked) return;

      if (el.canvas.width !== img.naturalWidth || el.canvas.height !== img.naturalHeight) {
        el.canvas.width = img.naturalWidth;
        el.canvas.height = img.naturalHeight;
      }
      ctx.drawImage(img, 0, 0);
      state.imgWidth = img.naturalWidth;
      state.imgHeight = img.naturalHeight;
      if (shot.source_width > 0 && shot.source_height > 0) {
        state.shotBounds = {
          x: Number(shot.origin_x) || 0,
          y: Number(shot.origin_y) || 0,
          width: Number(shot.source_width),
          height: Number(shot.source_height),
        };
      } else {
        state.shotBounds = null;
      }
      state.hasFrame = true;
      el.canvasEmpty.classList.add('hidden');

      const ms = Math.round(performance.now() - t0);
      const kb = Math.round((shot.size_bytes || (shot.base64.length * 0.75)) / 1024);
      el.frameStats.textContent = `${shot.width || img.naturalWidth}×${shot.height || img.naturalHeight} · ${kb} KB · ${ms} ms`;
    } catch (e) {
      if (e.status === 401 || e.status === 403) return;
      el.frameStats.textContent = 'capture err';
    } finally {
      state.shotInFlight = false;
    }
  }

  function buttonName(btn) {
    if (btn === 2) return 'right';
    if (btn === 1) return 'middle';
    return 'left';
  }

  el.canvas.addEventListener('contextmenu', (e) => e.preventDefault());

  el.canvas.addEventListener('mousemove', (e) => {
    const pt = clientToScreen(e.clientX, e.clientY);
    if (pt) el.coordStats.textContent = `${pt.x}, ${pt.y}`;
  });

  el.canvas.addEventListener('mousedown', (e) => {
    if (state.locked) return;
    el.canvas.focus();
    const pt = clientToScreen(e.clientX, e.clientY);
    if (!pt) return;
    state.pointerDown = {
      x: pt.x, y: pt.y,
      cx: e.clientX, cy: e.clientY,
      btn: buttonName(e.button),
    };
  });

  window.addEventListener('mouseup', (e) => {
    if (!state.pointerDown) return;
    const start = state.pointerDown;
    state.pointerDown = null;
    if (state.locked) return;
    const end = clientToScreen(e.clientX, e.clientY);
    if (!end) return;

    const dist = Math.hypot(e.clientX - start.cx, e.clientY - start.cy);
    if (dist >= 6) {
      if (state.pendingClickTimer) {
        clearTimeout(state.pendingClickTimer);
        state.pendingClickTimer = null;
      }
      spawnRipple(start.cx, start.cy, start.btn === 'right');
      spawnRipple(e.clientX, e.clientY, start.btn === 'right');
      callTool('mouse_action', {
        action: 'drag',
        x: start.x, y: start.y,
        x2: end.x, y2: end.y,
        button: start.btn,
      }).then(() => setTimeout(captureFrame, 120))
        .catch(err => showBanner('mouse drag failed: ' + err.message));
    } else if (e.detail < 2) {
      const cx = e.clientX;
      const cy = e.clientY;
      const btn = start.btn;
      const tx = end.x;
      const ty = end.y;
      const fireClick = () => {
        if (state.locked) return;
        spawnRipple(cx, cy, btn === 'right');
        callTool('mouse_action', {
          action: 'click',
          x: tx, y: ty,
          button: btn,
        }).then(() => setTimeout(captureFrame, 100))
          .catch(err => showBanner('mouse click failed: ' + err.message));
      };
      if (btn === 'left') {
        if (state.pendingClickTimer) clearTimeout(state.pendingClickTimer);
        state.pendingClickTimer = setTimeout(() => {
          state.pendingClickTimer = null;
          fireClick();
        }, 200);
      } else {
        fireClick();
      }
    }
  });

  el.canvas.addEventListener('dblclick', (e) => {
    if (state.pendingClickTimer) {
      clearTimeout(state.pendingClickTimer);
      state.pendingClickTimer = null;
    }
    if (state.locked) return;
    e.preventDefault();
    const pt = clientToScreen(e.clientX, e.clientY);
    if (!pt) return;
    spawnRipple(e.clientX, e.clientY, false);
    callTool('mouse_action', {
      action: 'double_click',
      x: pt.x, y: pt.y,
      button: 'left',
    }).then(() => setTimeout(captureFrame, 120))
      .catch(err => showBanner('double_click failed: ' + err.message));
  });

  el.canvas.addEventListener('wheel', (e) => {
    if (state.locked) return;
    e.preventDefault();
    const now = Date.now();
    if (now - state.lastScrollAt < 80) return;
    state.lastScrollAt = now;
    const pt = clientToScreen(e.clientX, e.clientY);
    if (!pt) return;
    const dy = e.deltaY === 0 ? 0 : (e.deltaY > 0 ? -3 : 3);
    const dx = e.deltaX === 0 ? 0 : (e.deltaX > 0 ? 3 : -3);
    callTool('mouse_action', { action: 'scroll', x: pt.x, y: pt.y, dx, dy })
      .then(() => setTimeout(captureFrame, 120))
      .catch(err => showBanner('scroll failed: ' + err.message));
  }, { passive: false });

  // --- Keyboard & Clipboard ---
  function updateSendKeysBtn() {
    el.btnSendKeys.textContent = state.sendKeys ? 'Send keys: ON' : 'Send keys: OFF';
    el.btnSendKeys.className = 'sm' + (state.sendKeys ? ' active' : '');
    el.canvas.classList.toggle('keys-active', state.sendKeys);
  }

  el.btnSendKeys.addEventListener('click', () => {
    state.sendKeys = !state.sendKeys;
    updateSendKeysBtn();
    if (state.sendKeys) el.canvas.focus();
  });

  function mapSpecialKey(k) {
    const m = {
      Enter: 'enter', Backspace: 'backspace', Tab: 'tab', Escape: 'escape',
      Delete: 'delete', Home: 'home', End: 'end',
      PageUp: 'pageup', PageDown: 'pagedown',
      ArrowUp: 'up', ArrowDown: 'down', ArrowLeft: 'left', ArrowRight: 'right',
      ' ': 'space',
    };
    if (m[k]) return m[k];
    if (/^F([1-9]|1[0-2])$/.test(k)) return k.toLowerCase();
    return null;
  }

  window.addEventListener('keydown', (e) => {
    if (!state.sendKeys || state.locked) return;
    const tag = (e.target && e.target.tagName) ? e.target.tagName.toLowerCase() : '';
    if (tag === 'input' || tag === 'textarea' || tag === 'select') return;

    // Ignore bare modifier presses
    if (
      e.key === 'Control' || e.key === 'Shift' || e.key === 'Alt' ||
      e.key === 'AltGraph' || e.key === 'Meta' || e.key === 'OS'
    ) return;

    e.preventDefault();

    // Spanish/international AltGr chars (@ # ~ € [ ] { } \ |) may also set ctrlKey+altKey.
    if (typeof e.getModifierState === 'function' && e.getModifierState('AltGraph') && e.key.length === 1) {
      callTool('keyboard_action', { action: 'type', text: e.key })
        .then(() => setTimeout(captureFrame, 80))
        .catch(err => showBanner('key type failed: ' + err.message));
      return;
    }

    const mods = [];
    if (e.ctrlKey) mods.push('ctrl');
    if (e.altKey) mods.push('alt');
    if (e.metaKey) mods.push('win');
    if (e.shiftKey && mods.length > 0) mods.push('shift');

    const special = mapSpecialKey(e.key);
    if (mods.length > 0) {
      const keyToken = special || (e.key.length === 1 ? e.key.toLowerCase() : null);
      if (!keyToken) return;
      callTool('keyboard_action', { action: 'hotkey', keys: [...mods, keyToken] })
        .then(() => setTimeout(captureFrame, 100))
        .catch(err => showBanner('hotkey failed: ' + err.message));
    } else if (special) {
      callTool('keyboard_action', { action: 'press', keys: [special] })
        .then(() => setTimeout(captureFrame, 80))
        .catch(err => showBanner('key press failed: ' + err.message));
    } else if (e.key.length === 1) {
      callTool('keyboard_action', { action: 'type', text: e.key })
        .catch(err => showBanner('key type failed: ' + err.message));
    }
  });

  $('hotkey-strip').addEventListener('click', (e) => {
    const btn = e.target.closest('button');
    if (!btn || state.locked) return;
    const hk = btn.getAttribute('data-hotkey');
    const pr = btn.getAttribute('data-press');
    if (hk) {
      callTool('keyboard_action', { action: 'hotkey', keys: hk.split(',') })
        .then(() => setTimeout(captureFrame, 120))
        .catch(err => showBanner('hotkey failed: ' + err.message));
    } else if (pr) {
      callTool('keyboard_action', { action: 'press', keys: [pr] })
        .then(() => setTimeout(captureFrame, 100))
        .catch(err => showBanner('key press failed: ' + err.message));
    }
  });

  async function sendTypedText() {
    const text = el.typeInput.value;
    if (!text || state.locked) return;
    try {
      await callTool('keyboard_action', { action: 'type', text });
      el.typeInput.value = '';
      setTimeout(captureFrame, 120);
    } catch (e) {
      showBanner('type text failed: ' + e.message);
    }
  }
  $('btn-type-send').addEventListener('click', sendTypedText);
  el.typeInput.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') {
      e.preventDefault();
      sendTypedText();
    }
  });

  $('btn-clip-pull').addEventListener('click', async () => {
    if (state.locked) return;
    try {
      const res = await callTool('clipboard_get', {});
      const txt = typeof res === 'string' ? res : ((res && (res.text ?? res.content)) || '');
      el.typeInput.value = txt;
      try { await navigator.clipboard.writeText(txt); } catch {}
      showBanner(`Pulled ${txt.length} chars from remote clipboard`, 'ok');
      setTimeout(hideBanner, 2500);
    } catch (e) {
      showBanner('clipboard pull failed: ' + e.message);
    }
  });

  $('btn-clip-push').addEventListener('click', async () => {
    if (state.locked) return;
    const text = el.typeInput.value;
    try {
      await callTool('clipboard_set', { text });
      showBanner(`Pushed ${text.length} chars to remote clipboard`, 'ok');
      setTimeout(hideBanner, 2500);
    } catch (e) {
      showBanner('clipboard push failed: ' + e.message);
    }
  });

  // --- Two-step inline confirmation button helper ---
  function confirmArmed(btn, key) {
    if (btn.classList.contains('armed')) {
      btn.classList.remove('armed');
      const t = state.armedTimers.get(key);
      if (t) clearTimeout(t);
      state.armedTimers.delete(key);
      return true;
    }
    const orig = btn.textContent;
    btn.dataset.origLabel = orig;
    btn.textContent = 'Confirm?';
    btn.classList.add('armed');
    const t = setTimeout(() => {
      btn.classList.remove('armed');
      btn.textContent = btn.dataset.origLabel || orig;
      state.armedTimers.delete(key);
    }, 3000);
    state.armedTimers.set(key, t);
    return false;
  }

  // --- Window Switcher ---
  async function refreshWindows() {
    if (state.locked) return;
    const gen = state.sessionGen;
    try {
      const args = { include_empty: false };
      const f = el.winFilter.value.trim();
      if (f) args.filter = f;
      const res = await callTool('list_windows', args);
      if (gen !== state.sessionGen || state.locked) return;
      const list = Array.isArray(res) ? res : (Array.isArray(res && res.windows) ? res.windows : []);
      state.windows = list;
      renderWindows();
    } catch (e) {
      if (gen !== state.sessionGen || state.locked) return;
      if (e.status === 401 || e.status === 403) return;
      el.winList.innerHTML = `<div style="color:#fca5a5;font-size:11.5px;padding:8px">${esc(e.message)}</div>`;
    }
  }

  function renderWindows() {
    const f = el.winFilter.value.trim().toLowerCase();
    const list = f ? state.windows.filter(w => String(w.title || '').toLowerCase().includes(f)) : state.windows;
    el.winCount.textContent = String(list.length);
    if (!list.length) {
      el.winList.innerHTML = '<div style="color:var(--dim);font-size:11.5px;padding:8px">No matching windows.</div>';
      return;
    }
    el.winList.innerHTML = list.map(w => {
      const id = esc(String(w.id));
      const title = esc(w.title || '(untitled)');
      const badges = [];
      if (w.is_active) badges.push('ACTIVE');
      if (w.is_minimized) badges.push('MIN');
      return `<div class="win-item${w.is_active ? ' active' : ''}" data-win-id="${id}">
        <div class="win-title" data-win-act="focus" title="${title}">${title}</div>
        <div class="win-meta">
          <span>PID ${esc(String(w.pid ?? '?'))} · ${esc(String(w.width ?? '?'))}×${esc(String(w.height ?? '?'))}</span>
          <span>${esc(badges.join(' '))}</span>
        </div>
        <div class="win-actions">
          <button class="sm" data-win-act="focus">Focus</button>
          <button class="sm" data-win-act="${w.is_minimized ? 'restore' : 'minimize'}">${w.is_minimized ? 'Restore' : 'Min'}</button>
          <button class="sm" data-win-act="maximize">Max</button>
          <button class="sm danger" data-win-act="close">Close</button>
        </div>
      </div>`;
    }).join('');
  }

  el.winList.addEventListener('click', async (e) => {
    const target = e.target.closest('[data-win-act]');
    if (!target || state.locked) return;
    const card = target.closest('[data-win-id]');
    if (!card) return;
    const id = Number(card.getAttribute('data-win-id'));
    const action = target.getAttribute('data-win-act');
    if (action === 'close' && !confirmArmed(target, 'win-close-' + id)) return;
    try {
      await callTool('window_action', { id, action });
      setTimeout(() => { refreshWindows(); captureFrame(); }, 180);
    } catch (err) {
      showBanner(`window_action(${action}) failed: ${err.message}`);
    }
  });

  $('btn-win-refresh').addEventListener('click', refreshWindows);
  el.winFilter.addEventListener('input', renderWindows);

  // --- Quick Terminal ---
  function appendTerm(text) {
    el.termOut.textContent += text;
    el.termOut.scrollTop = el.termOut.scrollHeight;
  }

  function setActiveJob(jobId, status) {
    state.activeJobId = jobId || null;
    if (jobId) {
      el.jobPill.textContent = `${jobId} · ${status}`;
      el.jobPill.classList.remove('hidden');
      el.btnTermCancel.classList.toggle('hidden', status !== 'running' && status !== 'queued');
    } else {
      el.jobPill.classList.add('hidden');
      el.btnTermCancel.classList.add('hidden');
    }
  }

  async function runTerminalCommand() {
    const cmd = el.termCmd.value.trim();
    if (!cmd || state.locked || state.termInFlight) return;
    state.termInFlight = true;
    if (state.cmdHistory[state.cmdHistory.length - 1] !== cmd) {
      state.cmdHistory.push(cmd);
      saveHistory();
    }
    state.histIdx = state.cmdHistory.length;
    el.termCmd.value = '';

    const args = { command: cmd, lane: 'fast', wait_seconds: 15 };
    const sh = el.termShell.value.trim();
    const cwd = el.termCwd.value.trim();
    if (sh) args.shell = sh;
    if (cwd) args.cwd = cwd;

    appendTerm(`\n$ ${cmd}\n`);
    el.btnTermRun.disabled = true;
    const gen = state.sessionGen;
    try {
      let snap = await callTool('remote_exec', args);
      if (gen !== state.sessionGen) return;
      if (snap.output) appendTerm(snap.output);
      setActiveJob(snap.job_id, snap.status);

      let offset = Number(snap.next_offset || 0);
      while ((snap.status === 'queued' || snap.status === 'running') && gen === state.sessionGen && !state.locked) {
        snap = await callTool('wait_job', { job_id: snap.job_id, timeout_sec: 15, log_offset: offset });
        if (snap.output) appendTerm(snap.output);
        offset = Number(snap.next_offset || offset);
        setActiveJob(snap.job_id, snap.status);
      }

      const code = snap.exit_code != null ? ` (exit ${snap.exit_code})` : '';
      const err = snap.error ? ` — ${snap.error}` : '';
      appendTerm(`\n[${snap.status || 'done'}${code}${err}]\n`);
      setActiveJob(snap.job_id, snap.status || 'done');
    } catch (e) {
      if (e.status !== 401 && e.status !== 403) {
        appendTerm(`[error: ${e.message}]\n`);
      }
      setActiveJob(null, '');
    } finally {
      if (gen === state.sessionGen) {
        state.termInFlight = false;
        el.btnTermRun.disabled = false;
      }
    }
  }

  $('btn-term-run').addEventListener('click', runTerminalCommand);
  $('btn-term-clear').addEventListener('click', () => { el.termOut.textContent = ''; });
  el.btnTermCancel.addEventListener('click', async () => {
    if (!state.activeJobId || state.locked) return;
    try {
      await callTool('cancel_job', { job_id: state.activeJobId });
      appendTerm(`\n[cancel requested for ${state.activeJobId}]\n`);
    } catch (e) {
      showBanner('cancel_job failed: ' + e.message);
    }
  });
  el.wsChips.addEventListener('click', (e) => {
    const b = e.target.closest('button[data-cwd]');
    if (b) el.termCwd.value = b.getAttribute('data-cwd') || '';
  });
  el.termCmd.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') {
      e.preventDefault();
      runTerminalCommand();
    } else if (e.key === 'ArrowUp') {
      if (!state.cmdHistory.length) return;
      e.preventDefault();
      state.histIdx = Math.max(0, state.histIdx - 1);
      el.termCmd.value = state.cmdHistory[state.histIdx] || '';
    } else if (e.key === 'ArrowDown') {
      if (!state.cmdHistory.length) return;
      e.preventDefault();
      state.histIdx = Math.min(state.cmdHistory.length, state.histIdx + 1);
      el.termCmd.value = state.cmdHistory[state.histIdx] || '';
    }
  });

  // --- Process Manager ---
  async function refreshProcesses() {
    if (state.locked) return;
    const gen = state.sessionGen;
    try {
      const args = { limit: 120 };
      const f = el.procFilter.value.trim();
      if (f) args.filter = f;
      const res = await callTool('process_list', args);
      if (gen !== state.sessionGen || state.locked) return;
      state.processes = Array.isArray(res && res.processes) ? res.processes : [];
      renderProcesses();
    } catch (e) {
      if (gen !== state.sessionGen || state.locked) return;
      if (e.status !== 401 && e.status !== 403) {
        showBanner('process_list failed: ' + e.message);
      }
    }
  }

  function renderProcesses() {
    const f = el.procFilter.value.trim().toLowerCase();
    let rows = f
      ? state.processes.filter(p => String(p.name || '').toLowerCase().includes(f) || String(p.pid).includes(f))
      : [...state.processes];

    const { key, dir } = state.procSort;
    const mul = dir === 'asc' ? 1 : -1;
    rows.sort((a, b) => {
      const va = a[key], vb = b[key];
      if (typeof va === 'number' && typeof vb === 'number') return (va - vb) * mul;
      return String(va || '').localeCompare(String(vb || '')) * mul;
    });

    el.procCount.textContent = `${rows.length} procs`;
    el.procTbody.innerHTML = rows.map(p => {
      const pid = esc(String(p.pid));
      return `<tr>
        <td class="num">${pid}</td>
        <td>${esc(p.name)}</td>
        <td class="num">${Number(p.cpu_percent || 0).toFixed(1)}</td>
        <td class="num">${Number(p.memory_mb || 0).toFixed(1)}</td>
        <td>${esc(p.status || '')}</td>
        <td><button class="sm danger" data-kill-pid="${pid}">Kill</button></td>
      </tr>`;
    }).join('');
  }

  el.procTbody.addEventListener('click', async (e) => {
    const btn = e.target.closest('button[data-kill-pid]');
    if (!btn || state.locked) return;
    const pid = Number(btn.getAttribute('data-kill-pid'));
    if (!confirmArmed(btn, 'kill-' + pid)) return;
    try {
      await callTool('process_kill', { pid });
      showBanner(`Sent kill to PID ${pid}`, 'ok');
      setTimeout(refreshProcesses, 350);
    } catch (err) {
      showBanner(`process_kill(${pid}) failed: ${err.message}`);
    }
  });

  document.querySelectorAll('table.proc-table th[data-sort]').forEach(th => {
    th.addEventListener('click', () => {
      const k = th.getAttribute('data-sort');
      if (state.procSort.key === k) {
        state.procSort.dir = state.procSort.dir === 'asc' ? 'desc' : 'asc';
      } else {
        state.procSort.key = k;
        state.procSort.dir = (k === 'name' || k === 'status') ? 'asc' : 'desc';
      }
      renderProcesses();
    });
  });

  $('btn-proc-refresh').addEventListener('click', refreshProcesses);
  el.procFilter.addEventListener('input', renderProcesses);
  el.procAuto.addEventListener('change', restartProcTimer);

  // --- Drawer Tabs ---
  document.querySelectorAll('.tab-btn[data-tab]').forEach(btn => {
    btn.addEventListener('click', () => {
      const tab = btn.getAttribute('data-tab');
      state.activeTab = tab;
      document.querySelectorAll('.tab-btn[data-tab]').forEach(b => b.classList.toggle('active', b === btn));
      $('tab-terminal').classList.toggle('hidden', tab !== 'terminal');
      $('tab-processes').classList.toggle('hidden', tab !== 'processes');
      if (!state.drawerOpen) {
        state.drawerOpen = true;
        el.drawerBody.classList.remove('collapsed');
        el.btnToggleDrawer.textContent = 'Hide';
      }
      if (tab === 'processes' && !state.locked) refreshProcesses();
    });
  });

  el.btnToggleDrawer.addEventListener('click', () => {
    state.drawerOpen = !state.drawerOpen;
    el.drawerBody.classList.toggle('collapsed', !state.drawerOpen);
    el.btnToggleDrawer.textContent = state.drawerOpen ? 'Hide' : 'Show';
  });

  // --- Global Controls ---
  el.selFps.addEventListener('change', restartShotTimer);
  el.selMonitor.addEventListener('change', () => {
    state.shotBounds = null;
    if (!state.locked) captureFrame();
  });
  $('btn-shot').addEventListener('click', captureFrame);
  $('btn-refresh-sys').addEventListener('click', () => {
    refreshSystem();
    refreshMonitors();
    refreshWindows();
    if (state.activeTab === 'processes') refreshProcesses();
  });
  $('btn-lock').addEventListener('click', () => lockConsole(''));
  $('btn-dismiss-banner').addEventListener('click', hideBanner);

  el.authForm.addEventListener('submit', (e) => {
    e.preventDefault();
    unlockWithToken(el.authInput.value);
  });

  // --- Boot ---
  const hashTok = extractTokenFromHash();
  let storedTok = null;
  try { storedTok = sessionStorage.getItem(TOKEN_KEY); } catch {}
  const initialTok = hashTok || storedTok;
  if (initialTok) {
    unlockWithToken(initialTok);
  } else {
    lockConsole('');
  }
})();
</script>
</body>
</html>
"####;

#[cfg(test)]
mod tests {
    use super::dashboard_html;

    #[test]
    fn html_shell_is_self_contained_and_secret_free() {
        let html = dashboard_html();
        assert!(html.starts_with("<!doctype html>"));
        assert!(html.contains("</html>"));
        assert!(!html.contains("http://"), "must not reference external http:// URLs");
        assert!(!html.contains("https://"), "must not reference external https:// URLs");
        assert!(html.contains("Content-Security-Policy"));
        assert!(html.contains("history.replaceState"));
        assert!(html.contains("sessionStorage"));
        assert!(html.contains("POST") || html.contains("'/mcp'"));
        assert!(html.contains("peer_handshake"));
        assert!(html.contains("capture_screen"));
        assert!(html.contains("mouse_action"));
        assert!(html.contains("keyboard_action"));
        assert!(html.contains("list_windows"));
        assert!(html.contains("window_action"));
        assert!(html.contains("remote_exec"));
        assert!(html.contains("process_list"));
        assert!(html.contains("process_kill"));
        assert!(html.contains("clipboard_get"));
        assert!(html.contains("clipboard_set"));
    }
}
