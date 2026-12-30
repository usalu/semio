#!/bin/sh
# 🖼️ Drafts the manga sheet of the swirl diffuser crate and renders the named scales: used-swirl-diffuser-crate-preview.sh "50 100" [--pose ID | --clip ID --t S]
K="$(cd "$(dirname "$0")/.." && pwd -P)"; T2="$K/../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"; D="$K/🗑️generated/tmp/manga-used-swirl-diffuser-crate"; s=used-swirl-diffuser-crate
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1); scales="$1"; shift; mkdir -p "$D"
python3 "$K/slot.py" python3 "$K/🧰️manga/run.py" --draft "$D" $s || exit 1
for n in $scales; do echo "1:$n"; python3 "$K/slot.py" "$BUN" "$T2/🧰️styled-model-preview.ts" --asset $s --style manga --scale "$n" --out "$D" --rendition "$D/$s.json" "$@" 2>&1 | tail -15; done
