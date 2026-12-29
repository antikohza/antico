#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"

WITH_HUB=1
BIN_SRC=""

while [[ $# -gt 0 ]]; do
  case "$1" in
    --with-hub)
      WITH_HUB=1
      shift
      ;;
    --no-hub)
      WITH_HUB=0
      shift
      ;;
    -h|--help)
      echo "Usage: $0 [--with-hub|--no-hub] [path/to/antico]"
      exit 0
      ;;
    *)
      if [[ -z "$BIN_SRC" ]]; then
        BIN_SRC="$1"
      else
        echo "Unexpected argument: $1" >&2
        exit 1
      fi
      shift
      ;;
  esac
done

BIN_SRC="${BIN_SRC:-${REPO_DIR}/target/release/antico}"
INSTALL_BIN="${HOME}/.local/bin/antico"
PLIST="${HOME}/Library/LaunchAgents/com.antico.daemon.plist"
HUB_PLIST="${HOME}/Library/LaunchAgents/com.antico.hub.plist"
DATA_DIR="${HOME}/.antico"
CONFIG="${DATA_DIR}/config.json"
LOG_DIR="${DATA_DIR}/logs"
LABEL="com.antico.daemon"
HUB_LABEL="com.antico.hub"
HUB_PORT=8780
DESKTOP_APP="${HOME}/Desktop/Antico.app"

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

if [[ "$WITH_HUB" -eq 1 ]]; then
  if "$INSTALL_BIN" --help 2>&1 | grep -qE '(^|[[:space:]])hub([[:space:]]|$)'; then
    cat > "$HUB_PLIST" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>${HUB_LABEL}</string>
  <key>ProgramArguments</key>
  <array>
    <string>${INSTALL_BIN}</string>
    <string>hub</string>
    <string>--bind</string>
    <string>127.0.0.1</string>
    <string>--port</string>
    <string>${HUB_PORT}</string>
  </array>
  <key>RunAtLoad</key><true/>
  <key>KeepAlive</key><true/>
  <key>StandardErrorPath</key><string>${LOG_DIR}/hub.err.log</string>
  <key>StandardOutPath</key><string>${LOG_DIR}/hub.out.log</string>
</dict>
</plist>
EOF
    launchctl bootout "$GUI_DOMAIN" "$HUB_PLIST" 2>/dev/null || true
    sleep 0.5
    if ! launchctl bootstrap "$GUI_DOMAIN" "$HUB_PLIST" 2>/dev/null; then
      launchctl kickstart -k "${GUI_DOMAIN}/${HUB_LABEL}" || echo "warning: could not start ${HUB_LABEL} LaunchAgent." >&2
    fi
    echo "Installed antico hub LaunchAgent at $HUB_PLIST (http://127.0.0.1:${HUB_PORT}, logs: ${LOG_DIR}/hub.{out,err}.log)"
  else
    echo "warning: installed antico binary does not expose 'hub' subcommand yet; skipping ${HUB_LABEL} LaunchAgent." >&2
  fi

  APP_SRC="${REPO_DIR}/macos/build/Antico.app"
  if [[ ! -d "$APP_SRC" && -f "${REPO_DIR}/macos/build_app.sh" ]]; then
    if command -v swiftc >/dev/null 2>&1; then
      bash "${REPO_DIR}/macos/build_app.sh" || echo "warning: failed to build Antico.app; skipping Desktop launcher." >&2
    else
      echo "warning: swiftc not found; skipping Antico.app build." >&2
    fi
  fi

  if [[ -d "$APP_SRC" ]]; then
    mkdir -p "${HOME}/Desktop"
    TMP_APP="${DESKTOP_APP}.tmp.$$"
    rm -rf "$TMP_APP"
    if command -v ditto >/dev/null 2>&1; then
      ditto "$APP_SRC" "$TMP_APP"
    else
      cp -R "$APP_SRC" "$TMP_APP"
    fi
    rm -rf "$DESKTOP_APP"
    mv "$TMP_APP" "$DESKTOP_APP"
    echo "Installed Desktop launcher at $DESKTOP_APP"
  fi
fi
