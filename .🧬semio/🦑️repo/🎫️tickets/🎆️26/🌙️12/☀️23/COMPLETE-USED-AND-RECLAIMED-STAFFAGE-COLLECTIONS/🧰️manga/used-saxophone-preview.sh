#!/bin/sh
# 🖼️ Authors the draft of the used saxophone and renders it: used-saxophone-preview.sh draft | look | lookpose <pose> | big <scale[-pose]> [x y w h] | <scale> [--pose ID | --clip ID --t S]
K="$(cd "$(dirname "$0")/.." && pwd -P)"; T2="$K/../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1); s=used-saxophone; D="$K/🗑️generated/tmp/manga-$s"; mkdir -p "$D"
case "$1" in
draft) python3 "$K/slot.py" python3 "$K/🧰️manga/run.py" --draft "$D" $s;;
look) python3 "$K/slot.py" "$BUN" "$T2/🧰️manga/look.ts" --asset "🪑️objects/$s" --scales 50,100,200,500 --rendition "$D/$s.json" && for n in 50 100 200 500; do mv "$T2/🗑️generated/manga/look/$s-$n.png" "$D/inked-$n.png"; done;;
lookpose) p=$2; python3 "$K/slot.py" "$BUN" "$T2/🧰️manga/look.ts" --asset "🪑️objects/$s" --scales 50,100,200,500 --rendition "$D/$s.json" --pose "$p" && for n in 50 100 200 500; do mv "$T2/🗑️generated/manga/look/$s-$n-$p.png" "$D/inked-$n-$p.png"; done;;
big) f="$T2/🗑️generated/manga/look/$s-$2.html"; python3 "$K/slot.py" "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" --headless=new --disable-gpu --hide-scrollbars --force-device-scale-factor=3 "--screenshot=$D/look-big-$2.png" --window-size=1700,480 "file://$f" 2>/dev/null; sips -c "${6:-1440}" "${5:-1800}" --cropOffset "${4:-0}" "${3:-0}" "$D/look-big-$2.png" --out "$D/big-$2.png" >/dev/null;;
*) n=$1; shift; python3 "$K/slot.py" "$BUN" "$T2/🧰️styled-model-preview.ts" --asset $s --style manga --scale "$n" --out "$D" --rendition "$D/$s.json" "$@" && mv "$D/manga/$s-s$n-contact.png" "$D/$n$(printf %s "$*" | tr -d ' ').png";;
esac
