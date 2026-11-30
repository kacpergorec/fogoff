#!/bin/sh
# Builds dist/FogOff.app, signed ad hoc. Optional argument: a Rust target triple.
set -eu
cd "$(dirname "$0")"
export MACOSX_DEPLOYMENT_TARGET=13.0
TARGET="${1:-}"
if [ -n "$TARGET" ]; then
  cargo build --release --target "$TARGET"
  BIN="target/$TARGET/release/fogoff"
else
  cargo build --release
  BIN=target/release/fogoff
fi
APP=dist/FogOff.app
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$BIN" "$APP/Contents/MacOS/FogOff"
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
  <key>LSMinimumSystemVersion</key><string>13.0</string>
  <key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
# The version has one source: Cargo.toml.
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
plutil -replace CFBundleShortVersionString -string "$VERSION" "$APP/Contents/Info.plist"
codesign --force --sign - "$APP"
echo "Done: $PWD/$APP"
