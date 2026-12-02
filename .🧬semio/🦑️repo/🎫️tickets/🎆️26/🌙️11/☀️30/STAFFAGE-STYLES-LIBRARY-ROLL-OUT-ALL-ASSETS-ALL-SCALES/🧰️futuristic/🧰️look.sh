#!/bin/sh
# 🔭️ Looks at one futuristic rendition at one scale: the 2D sheets through the real depiction and the 3D preview (axonometric views, silhouettes over the 2D drawing, validators, envelope).
# sh ./🧰️look.sh <slug> <scale> [2d|3d|both] [--pose id | --clip id --t s]   → ../🗑️generated/futuristic/<slug>-<scale>-*.png and ../🗑️generated/futuristic/s<scale>/futuristic/<slug>-contact.png
# The 3D preview is the tool of the approval ticket, restated for the scale in a generated copy (it is written for 1:50) and completed with the pens of every scale.
cd "$(dirname "$0")" || exit 1
slug=$1; scale=$2; what=${3:-both}; shift 3 2>/dev/null
T1="$(cd ../../../☀️29/STAFFAGE-STYLES-REALISTIC-GOOFY-AQUARELL-MANGA-FUTURISTIC-RETRO && pwd)"
G="$(cd .. && pwd)/🗑️generated/futuristic"
mkdir -p "$G"
CHROME="${CHROME:-/Applications/Google Chrome.app/Contents/MacOS/Google Chrome}"
if [ "$what" != "3d" ]; then
  sh ./🧰️run.sh ./🖼️render.ts "$slug" "$scale" "$@" | while read -r f rest; do
    case "$f" in *.svg) ;; *) echo "$f $rest"; continue ;; esac
    w=$(sed -E 's/.* width="([0-9]+)".*/\1/;q' "$f"); h=$(sed -E 's/.* height="([0-9]+)".*/\1/;q' "$f")
    "$CHROME" --headless=new --disable-gpu --hide-scrollbars --force-device-scale-factor=1 --window-size="$w,$h" --screenshot="${f%.svg}.png" "file://$f" >/dev/null 2>&1
    echo "${f%.svg}.png $w x $h $rest"
  done
fi
if [ "$what" != "2d" ]; then
  sed -e "s|^const HERE = dirname(fileURLToPath(import.meta.url));|const HERE = \"$T1\";|" \
      -e '/^if (style.pens?.\["50"\] !== undefined) clone.representations/d' \
      -e "s|^const style = \(.*\);$|const style0 = \1; const style = (await import(\"$PWD/🧰️pens.ts\")).completed(style0);|" \
      -e "s|\"50\"|\"$scale\"|g" -e "s|denominator: 50|denominator: $scale|g" -e "s|const mm = 0.05|const mm = $scale / 1000|" \
      -e "s|surfacesAt(a, 50, |surfacesAt(a, $scale, |" -e "s|slots.map, 50, |slots.map, $scale, |" -e "s|\"light-solid\", 50, |\"light-solid\", $scale, |" \
      -e "s|const k = 20 \* pxPerMm|const k = (1000 / $scale) * pxPerMm|" "$T1/🧰️styled-model-preview.ts" > "$G/preview-$scale.ts"
  px=$((8 * scale / 50))
  for try in 1 2 3; do
    sh ./🧰️run.sh "$G/preview-$scale.ts" --asset "$slug" --style futuristic --px-per-mm "$px" --out "$G/s$scale" "$@" > "$G/preview-$slug-$scale.log" 2>&1 && break
    grep -q "rasterising" "$G/preview-$slug-$scale.log" || break
  done
  grep -v "^ *at " "$G/preview-$slug-$scale.log" | head -40
fi
