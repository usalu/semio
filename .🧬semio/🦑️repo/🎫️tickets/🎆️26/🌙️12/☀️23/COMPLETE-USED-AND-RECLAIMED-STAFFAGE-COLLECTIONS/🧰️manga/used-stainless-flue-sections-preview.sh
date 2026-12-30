#!/bin/sh
# 🖼️ Authors the draft of the used flue sections and renders it: used-stainless-flue-sections-preview.sh draft | look | <scale> [--pose ID | --clip ID --t S]
K="$(cd "$(dirname "$0")/.." && pwd -P)"; T2="$K/../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1); s=used-stainless-flue-sections; D="$K/🗑️generated/tmp/manga-$s"; mkdir -p "$D"
case "$1" in
draft) python3 "$K/slot.py" python3 "$K/🧰️manga/run.py" --draft "$D" $s;;
look) python3 "$K/slot.py" "$BUN" "$T2/🧰️manga/look.ts" --asset "🧱️components/$s" --scales 50,100,200,500 --rendition "$D/$s.json" && for n in 50 100 200 500; do mv "$T2/🗑️generated/manga/look/$s-$n.png" "$D/inked-$n.png"; done;;
*) n=$1; shift; python3 "$K/slot.py" "$BUN" "$T2/🧰️styled-model-preview.ts" --asset $s --style manga --scale "$n" --out "$D" --rendition "$D/$s.json" "$@" && mv "$D/manga/$s-s$n-contact.png" "$D/$n$(printf %s "$*" | tr -d ' ').png";;
esac
