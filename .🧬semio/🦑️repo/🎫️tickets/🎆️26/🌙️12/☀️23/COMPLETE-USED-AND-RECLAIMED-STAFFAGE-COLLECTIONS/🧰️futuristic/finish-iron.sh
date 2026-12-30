#!/bin/sh
# 🏁 Writes one asset into the catalog, dates it, checks, publishes and keeps the four contact sheets: finish-iron.sh <folder> <slug> <pose> <clip> <t>
K="$(cd "$(dirname "$0")/.." && pwd)"; R="$(cd "$K/../../../../../../.." && pwd)"
T2="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"
S="$R/🎓️teaching/🏛️architecture/🧍️staffage"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
F="$1"; A="$2"; G="$K/🗑️generated/futuristic"
cd "$R" || exit 1
python3 "$K/slot.py" python3.12 "$K/🧰️futuristic/$A.py" | cut -c1-60
python3.12 - "$S/🗂️catalog/$F/$A/🎭️styles/futuristic/🔣️.json" "$(date +%F)" <<'PY'
import sys, pathlib
p = pathlib.Path(sys.argv[1]); t = p.read_text(encoding="utf-8")
p.write_text(t.replace('"created": "2026-11-30"', '"created": "' + sys.argv[2] + '"', 1), encoding="utf-8")
PY
grep -o '"created": "[0-9-]*"' "$S/🗂️catalog/$F/$A/🎭️styles/futuristic/🔣️.json"
python3 "$K/slot.py" "$BUN" "$K/publish.ts" "$A" 2>&1 | tail -3
python3 "$K/slot.py" "$BUN" "$T2/🧰️check-styles-all.ts" --style futuristic --asset "$A" 2>&1 | tail -4
python3 "$K/slot.py" "$BUN" "$T2/🧰️check-volumes.ts" --style futuristic --asset "$A" 2>&1 | tail -4
rm -rf "$G/try/$F/$A"; sh "$K/🧰️futuristic/sheets-iron.sh" "$A" "$3" "$4" "$5"
