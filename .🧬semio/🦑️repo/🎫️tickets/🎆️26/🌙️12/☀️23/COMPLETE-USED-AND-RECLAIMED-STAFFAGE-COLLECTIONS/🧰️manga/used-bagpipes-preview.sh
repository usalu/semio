#!/bin/sh
# 🖼️ Drafts the sheet of the bagpipes and previews it: preview.sh "<scales>" [--pose ID | --clip ID --t S]; preview.sh look [--pose ID] draws the inked 2D.
K="$(cd "$(dirname "$0")/.." && pwd -P)"; T2="$K/../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1); s=used-bagpipes; D="$K/🗑️generated/tmp/manga-$s"; n="$1"; shift
python3 "$K/slot.py" python3 "$K/🧰️manga/run.py" --draft "$D" $s || exit 1
python3 "$K/🧰️manga/$s-outline.py" "$D/$s.json" || exit 1
if [ "$n" = look ]; then python3 "$K/slot.py" "$BUN" "$T2/🧰️manga/look.ts" --asset "🪑️objects/$s" --scales 50,100,200,500 --rendition "$D/$s.json" "$@"; exit; fi
for i in $n; do echo "== 1:$i $*"; python3 "$K/slot.py" "$BUN" "$T2/🧰️styled-model-preview.ts" --asset $s --style manga --scale "$i" --out "$D" --rendition "$D/$s.json" "$@" 2>&1 | grep -vE '^ *$' | tail -14 | cut -c1-400; done
