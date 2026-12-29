#!/usr/bin/env bash
set -euo pipefail

BIN_SRC="${1:-$(dirname "$0")/../target/release/antico}"
INSTALL_BIN="${HOME}/.local/bin/antico"
PLIST="${HOME}/Library/LaunchAgents/com.antico.daemon.plist"
DATA_DIR="${HOME}/.antico"
CONFIG="${DATA_DIR}/config.json"
LOG_DIR="${DATA_DIR}/logs"
LABEL="com.antico.daemon"

if [[ ! -f "$BIN_SRC" ]]; then
  echo "antico binary not found at $BIN_SRC" >&2
  exit 1
fi

if [[ ! -f "$CONFIG" ]]; then
  echo "config.json not found at $CONFIG; run 'antico init ...' first." >&2
  exit 1
fi

# Read port and token_file from config.json when python3 is available; fall back to defaults.
PORT=8765
TOKEN_FILE="${DATA_DIR}/token"
if command -v python3 >/dev/null 2>&1; then
  PORT="$(python3 -c 'import json,sys; c=json.load(open(sys.argv[1])); print(c.get("port", 8765))' "$CONFIG" 2>/dev/null || echo 8765)"
  TOKEN_FILE="$(python3 -c 'import json,os,sys; c=json.load(open(sys.argv[1])); print(os.path.expanduser(c.get("token_file", "~/.antico/token")))' "$CONFIG" 2>/dev/null || echo "${DATA_DIR}/token")"
fi

mkdir -p "$(dirname "$INSTALL_BIN")" "$(dirname "$PLIST")" "$DATA_DIR" "$LOG_DIR"
cp "$BIN_SRC" "$INSTALL_BIN"
chmod 755 "$INSTALL_BIN"

if [[ -f "$TOKEN_FILE" ]]; then
  chmod 600 "$TOKEN_FILE"
fi

if command -v tailscale >/dev/null 2>&1; then
  tailscale serve --bg "http://127.0.0.1:${PORT}" || echo "warning: tailscale serve failed; run 'tailscale serve --bg http://127.0.0.1:${PORT}' manually." >&2
else
  echo "warning: tailscale CLI not found on PATH; run 'tailscale serve --bg http://127.0.0.1:${PORT}' after installing Tailscale." >&2
fi

cat > "$PLIST" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>${LABEL}</string>
  <key>ProgramArguments</key>
  <array>
    <string>${INSTALL_BIN}</string>
    <string>serve</string>
    <string>--config</string>
    <string>${CONFIG}</string>
  </array>
  <key>RunAtLoad</key><true/>
  <key>KeepAlive</key><true/>
  <key>StandardErrorPath</key><string>${LOG_DIR}/daemon.err.log</string>
  <key>StandardOutPath</key><string>${LOG_DIR}/daemon.out.log</string>
</dict>
</plist>
EOF

GUI_DOMAIN="gui/$(id -u)"
launchctl bootout "$GUI_DOMAIN" "$PLIST" 2>/dev/null || true
sleep 0.5
if ! launchctl bootstrap "$GUI_DOMAIN" "$PLIST" 2>/dev/null; then
  launchctl kickstart -k "${GUI_DOMAIN}/${LABEL}"
fi
echo "Installed antico daemon LaunchAgent at $PLIST (logs: ${LOG_DIR}/daemon.{out,err}.log)"
