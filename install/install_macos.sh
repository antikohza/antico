#!/usr/bin/env bash
set -euo pipefail

BIN_SRC="${1:-$(dirname "$0")/../target/release/antico}"
INSTALL_BIN="${HOME}/.local/bin/antico"
PLIST="${HOME}/Library/LaunchAgents/com.antico.daemon.plist"
CONFIG="${HOME}/.antico/config.json"

if [[ ! -f "$BIN_SRC" ]]; then
  echo "antico binary not found at $BIN_SRC" >&2
  exit 1
fi

mkdir -p "$(dirname "$INSTALL_BIN")" "$(dirname "$PLIST")" "${HOME}/.antico"
cp "$BIN_SRC" "$INSTALL_BIN"
chmod 755 "$INSTALL_BIN"

cat > "$PLIST" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>com.antico.daemon</string>
  <key>ProgramArguments</key>
  <array>
    <string>${INSTALL_BIN}</string>
    <string>serve</string>
    <string>--config</string>
    <string>${CONFIG}</string>
  </array>
  <key>RunAtLoad</key><true/>
  <key>KeepAlive</key><true/>
  <key>StandardErrorPath</key><string>${HOME}/.antico/daemon.err.log</string>
  <key>StandardOutPath</key><string>${HOME}/.antico/daemon.out.log</string>
</dict>
</plist>
EOF

launchctl bootout "gui/$(id -u)" "$PLIST" 2>/dev/null || true
launchctl bootstrap "gui/$(id -u)" "$PLIST"
echo "Installed antico daemon LaunchAgent at $PLIST"
