#!/bin/sh
# 🎞️ Builds the goofy rendition of one asset and stacks its look sheets: sh c-sheet.sh <slug> "<scales>" [look arguments, e.g. --pose id]; runs <slug>.py, `b-look.ts look` per scale (validators, envelopes, silhouettes) and writes ../🗑️generated/goofy/c-sheet-<slug>.png with one row per scale.
cd "$(dirname "$0")" || exit 1
slug="$1"; scales="$2"; shift 2
bun=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun 2>/dev/null | head -1)
out="$PWD/../🗑️generated/goofy"
python3 "./$slug.py" || exit 1
tag=""; [ "$1" = "--pose" ] && tag="-$2"; [ "$1" = "--clip" ] && tag="-$2-$4"
rows=""; count=0
for s in $scales; do
  repo capacity run --memory=1500 --cpu=1 -- "$bun" ./b-look.ts look "$slug" --scale "$s" "$@" 2>&1 | grep -E "^==|validate|kernel|envelope rest|^  |3D vs 2D" | cut -c1-420
  rows="$rows<img src=\"b-look-$slug-$s$tag.png\" style=\"display:block;width:1500px\">"
  count=$((count + 1))
done
printf '<html><body style="margin:0;background:#fff">%s</body></html>' "$rows" > "$out/c-sheet-$slug.html"
repo capacity run --memory=1500 --cpu=1 -- "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" --headless=new --disable-gpu --hide-scrollbars --force-device-scale-factor=1 --window-size="1500,$((count * 630))" --screenshot="$out/c-sheet-$slug.png" "file://$out/c-sheet-$slug.html" >/dev/null 2>&1
echo "$out/c-sheet-$slug.png"
