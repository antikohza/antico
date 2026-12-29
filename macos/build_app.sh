#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
BUILD_DIR="${SCRIPT_DIR}/build"
APP_DIR="${BUILD_DIR}/Antico.app"
CONTENTS_DIR="${APP_DIR}/Contents"
MACOS_DIR="${CONTENTS_DIR}/MacOS"
RESOURCES_DIR="${CONTENTS_DIR}/Resources"
WORK_DIR="$(mktemp -d)"

trap 'rm -rf "$WORK_DIR"' EXIT

for tool in swiftc codesign; do
  if ! command -v "$tool" >/dev/null 2>&1; then
    echo "error: required tool '$tool' not found" >&2
    exit 1
  fi
done

rm -rf "$APP_DIR"
mkdir -p "$MACOS_DIR" "$RESOURCES_DIR"

echo "Compiling AnticoApp.swift..."
swiftc \
  -O \
  -swift-version 5 \
  -parse-as-library \
  -o "${MACOS_DIR}/Antico" \
  "${SCRIPT_DIR}/AnticoApp.swift" \
  -framework Cocoa \
  -framework WebKit \
  -framework Carbon \
  -framework UserNotifications

cp "${SCRIPT_DIR}/Info.plist" "${CONTENTS_DIR}/Info.plist"

# Generate monochrome AppIcon.icns via CoreGraphics/AppKit when iconutil + sips are available.
if command -v iconutil >/dev/null 2>&1 && command -v sips >/dev/null 2>&1 && command -v swift >/dev/null 2>&1; then
  ICONSET_DIR="${WORK_DIR}/AppIcon.iconset"
  MASTER_PNG="${WORK_DIR}/icon_1024.png"
  mkdir -p "$ICONSET_DIR"

  cat > "${WORK_DIR}/gen_icon.swift" <<'SWIFT'
import Cocoa

let outPath = CommandLine.arguments[1]
let size = 1024
let rep = NSBitmapImageRep(
    bitmapDataPlanes: nil,
    pixelsWide: size,
    pixelsHigh: size,
    bitsPerSample: 8,
    samplesPerPixel: 4,
    hasAlpha: true,
    isPlanar: false,
    colorSpaceName: .deviceRGB,
    bytesPerRow: 0,
    bitsPerPixel: 0
)!

NSGraphicsContext.saveGraphicsState()
let ctx = NSGraphicsContext(bitmapImageRep: rep)!
NSGraphicsContext.current = ctx

let full = NSRect(x: 0, y: 0, width: size, height: size)
let pad: CGFloat = 100
let cardRect = full.insetBy(dx: pad, dy: pad)
let radius: CGFloat = 185

let bg = NSColor(srgbRed: 10.0/255.0, green: 10.0/255.0, blue: 10.0/255.0, alpha: 1.0)
let ringSubtle = NSColor(srgbRed: 42.0/255.0, green: 42.0/255.0, blue: 42.0/255.0, alpha: 1.0)
let border = NSColor(srgbRed: 38.0/255.0, green: 38.0/255.0, blue: 38.0/255.0, alpha: 1.0)
let ink = NSColor(srgbRed: 250.0/255.0, green: 250.0/255.0, blue: 250.0/255.0, alpha: 1.0)

let card = NSBezierPath(roundedRect: cardRect, xRadius: radius, yRadius: radius)
bg.setFill()
card.fill()

// Subtle outer guide axis & halo matching assets/logo-dark.svg
card.addClip()
let cx = full.midX
let cy = full.midY

let axis = NSBezierPath()
axis.move(to: NSPoint(x: cardRect.minX + 64, y: cy))
axis.line(to: NSPoint(x: cardRect.maxX - 64, y: cy))
axis.lineWidth = 5
ringSubtle.setStroke()
axis.stroke()

let haloR: CGFloat = 290
let halo = NSBezierPath(ovalIn: NSRect(x: cx - haloR, y: cy - haloR, width: haloR * 2, height: haloR * 2))
halo.lineWidth = 5
ringSubtle.setStroke()
halo.stroke()

// Interlocking twin rings
let r: CGFloat = 190
let off: CGFloat = 124
let leftC = NSPoint(x: cx - off, y: cy)
let rightC = NSPoint(x: cx + off, y: cy)

ink.setStroke()
let leftRing = NSBezierPath(ovalIn: NSRect(x: leftC.x - r, y: leftC.y - r, width: r * 2, height: r * 2))
leftRing.lineWidth = 24
leftRing.stroke()

let rightRing = NSBezierPath(ovalIn: NSRect(x: rightC.x - r, y: rightC.y - r, width: r * 2, height: r * 2))
rightRing.lineWidth = 24
rightRing.stroke()

let bridge = NSBezierPath()
bridge.move(to: leftC)
bridge.line(to: rightC)
bridge.lineWidth = 20
bridge.lineCapStyle = .round
bridge.stroke()

// Endpoint dots
for pt in [leftC, rightC] {
    let dr: CGFloat = 20
    let d = NSBezierPath(ovalIn: NSRect(x: pt.x - dr, y: pt.y - dr, width: dr * 2, height: dr * 2))
    ink.setFill()
    d.fill()
}

// Center punched dot
let cr: CGFloat = 26
let centerDot = NSBezierPath(ovalIn: NSRect(x: cx - cr, y: cy - cr, width: cr * 2, height: cr * 2))
bg.setFill()
centerDot.fill()
ink.setStroke()
centerDot.lineWidth = 14
centerDot.stroke()

NSGraphicsContext.restoreGraphicsState()

// Crisp monochrome border drawn unclipped
let outerBorder = NSBezierPath(roundedRect: cardRect.insetBy(dx: 3, dy: 3), xRadius: radius - 3, yRadius: radius - 3)
outerBorder.lineWidth = 6
let ctx2 = NSGraphicsContext(bitmapImageRep: rep)!
NSGraphicsContext.saveGraphicsState()
NSGraphicsContext.current = ctx2
border.setStroke()
outerBorder.stroke()
NSGraphicsContext.restoreGraphicsState()

let png = rep.representation(using: .png, properties: [:])!
try png.write(to: URL(fileURLWithPath: outPath))
SWIFT

  swift "${WORK_DIR}/gen_icon.swift" "$MASTER_PNG"

  for spec in \
    "16:icon_16x16.png" \
    "32:icon_16x16@2x.png" \
    "32:icon_32x32.png" \
    "64:icon_32x32@2x.png" \
    "128:icon_128x128.png" \
    "256:icon_128x128@2x.png" \
    "256:icon_256x256.png" \
    "512:icon_256x256@2x.png" \
    "512:icon_512x512.png" \
    "1024:icon_512x512@2x.png"
  do
    px="${spec%%:*}"
    name="${spec##*:}"
    sips -z "$px" "$px" "$MASTER_PNG" --out "${ICONSET_DIR}/${name}" >/dev/null
  done

  iconutil -c icns "$ICONSET_DIR" -o "${RESOURCES_DIR}/AppIcon.icns"
  echo "Generated ${RESOURCES_DIR}/AppIcon.icns"
else
  echo "warning: iconutil/sips/swift missing; skipping AppIcon.icns generation" >&2
fi

codesign --force --deep --sign - "$APP_DIR"
codesign --verify --deep --strict "$APP_DIR"

echo "Built and signed: ${APP_DIR}"
