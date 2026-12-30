#!/bin/sh
# 🏁 Writes one asset into the catalog, dates it, checks, publishes and keeps the four contact sheets: finish-park.sh <folder> <slug> <pose> <clip> <t>
K="$(cd "$(dirname "$0")/.." && pwd)"; R="$(cd "$K/../../../../../../.." && pwd)"
T2="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"
S="$R/🎓️teaching/🏛️architecture/🧍️staffage"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
F="$1"; A="$2"; G="$K/🗑️generated/futuristic"
cd "$R" || exit 1
python3 "$K/slot.py" python3.12 "$K/🧰️futuristic/$A.py" | cut -c1-60
python3.12 - "$S/🗂️catalog/$F/$A/🎭️styles/futuristic/🔣️.json" <<'PY'
import sys, pathlib
p = pathlib.Path(sys.argv[1]); t = p.read_text(encoding="utf-8")
p.write_text(t.replace('"created": "2026-11-30"', '"created": "2026-12-23"', 1), encoding="utf-8")
PY
grep -o '"created": "[0-9-]*"' "$S/🗂️catalog/$F/$A/🎭️styles/futuristic/🔣️.json"
python3 "$K/slot.py" "$BUN" "$K/publish.ts" "$A" 2>&1 | tail -3
python3 "$K/slot.py" "$BUN" "$T2/🧰️check-styles-all.ts" --style futuristic --asset "$A" 2>&1 | tail -4
python3 "$K/slot.py" "$BUN" "$T2/🧰️check-volumes.ts" --style futuristic --asset "$A" 2>&1 | tail -4
P() { python3 "$K/slot.py" "$BUN" "$T2/🧰️styled-model-preview.ts" --asset "$A" --style futuristic --out "$G" "$@" 2>&1 | grep -E "==|validators|envelope pose|silhouette" | grep -v -E "validators.*: ok$| 0\.0 % \| 3D vs realistic 2D 0\.0 %$"; }
P --scale 50 --pose "$3"; mv "$G/futuristic/$A-s50-contact.png" "$G/futuristic/pose-$A.png"
P --scale 50 --clip "$4" --t "$5"; mv "$G/futuristic/$A-s50-contact.png" "$G/futuristic/clip-$A.png"
for n in 50 100 200 500; do P --scale $n; done
find "$G/futuristic" -type f -name "$A-s*" ! -name "*-contact.png" -delete
rm -rf "$G/try/$F/$A"
ls "$G/futuristic" | grep "$A"
