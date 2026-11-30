#!/bin/sh
# Buduje dist/FogOff.app z podpisem ad-hoc.
set -eu
cd "$(dirname "$0")"
cargo build --release
APP=dist/FogOff.app
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp target/release/fogoff "$APP/Contents/MacOS/FogOff"
cp assets/AppIcon.icns assets/menubar.png "$APP/Contents/Resources/"
cat > "$APP/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>FogOff</string>
  <key>CFBundleIdentifier</key><string>pl.deploys.fogoff</string>
  <key>CFBundleExecutable</key><string>FogOff</string>
  <key>CFBundleIconFile</key><string>AppIcon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>0.1.0</string>
  <key>CFBundleVersion</key><string>1</string>
  <key>LSUIElement</key><true/>
  <key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
codesign --force --sign - "$APP"
echo "Gotowe: $PWD/$APP"
