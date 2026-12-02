#!/bin/sh
# 🗞️ One picture of one asset at the scales given: the light and dark 2D sheets and the 3D contact sheet per scale → ../🗑️generated/futuristic/<slug>-sheet.png
# sh ./🧰️sheet.sh <slug> [2d|3d|both] <scale…>
cd "$(dirname "$0")" || exit 1
slug=$1; what=$2; shift 2
G="$(cd .. && pwd)/🗑️generated/futuristic"
CHROME="${CHROME:-/Applications/Google Chrome.app/Contents/MacOS/Google Chrome}"
html="<html><body style='margin:0;background:#fff;width:1500px'>"
for scale in "$@"; do
  sh ./🧰️look.sh "$slug" "$scale" "$what" | grep -E "ENVELOPE|issue|volume-|style-|Error|error|deviation" | sed "s/^/1:$scale /"
  html="$html<div style='font:bold 13px sans-serif'>1:$scale</div>"
  if [ "$what" != "3d" ]; then for f in "$G/$slug-$scale-"*-light-solid.png "$G/$slug-$scale-"*-dark-solid.png; do html="$html<img src='file://$f' style='width:745px;max-height:520px;object-fit:contain'>"; done; fi
  if [ "$what" != "2d" ]; then html="$html<br><img src='file://$G/s$scale/futuristic/$slug-contact.png' style='width:1500px;max-height:700px;object-fit:contain'>"; fi
done
echo "$html</body></html>" > "$G/$slug-sheet.html"
h=$(( $# * (${SHEET_ROW:-1150}) )); [ "$what" = "2d" ] && h=$(( $# * 545 )); [ "$what" = "3d" ] && h=$(( $# * 720 ))
"$CHROME" --headless=new --disable-gpu --hide-scrollbars --force-device-scale-factor=1 --window-size="1500,$h" --screenshot="$G/$slug-sheet.png" "file://$G/$slug-sheet.html" >/dev/null 2>&1
echo "$G/$slug-sheet.png"
