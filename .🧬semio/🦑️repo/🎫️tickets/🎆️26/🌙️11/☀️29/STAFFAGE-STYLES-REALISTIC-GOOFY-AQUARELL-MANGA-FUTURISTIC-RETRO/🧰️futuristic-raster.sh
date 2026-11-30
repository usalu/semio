#!/bin/sh
# 🖼️ Rasterises the futuristic preview SVGs of 🗑️generated/futuristic to PNG with a headless browser (no rsvg-convert on this host): sh ./🧰️futuristic-raster.sh [name-filter]
cd "$(dirname "$0")/🗑️generated/futuristic" || exit 1
for f in *"$1"*.svg; do
  w=$(sed -E 's/.* width="([0-9]+)".*/\1/;q' "$f"); h=$(sed -E 's/.* height="([0-9]+)".*/\1/;q' "$f")
  "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" --headless=new --disable-gpu --hide-scrollbars --force-device-scale-factor=1 --window-size="$w,$h" --screenshot="$PWD/${f%.svg}.png" "file://$PWD/$f" >/dev/null 2>&1
  echo "${f%.svg}.png $w x $h"
done
