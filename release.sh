#!/bin/sh
# Builds FogOff-apple-silicon.zip and FogOff-intel.zip into dist/release/.
set -eu
cd "$(dirname "$0")"
OUT="$(mktemp -d)"
for pair in aarch64-apple-darwin:apple-silicon x86_64-apple-darwin:intel; do
  ./build.sh "${pair%%:*}"
  ditto -c -k --keepParent dist/FogOff.app "$OUT/FogOff-${pair##*:}.zip"
done
# Leave a native build behind for local use.
./build.sh
mkdir -p dist/release
mv "$OUT"/*.zip dist/release/
rmdir "$OUT"
ls -l dist/release
