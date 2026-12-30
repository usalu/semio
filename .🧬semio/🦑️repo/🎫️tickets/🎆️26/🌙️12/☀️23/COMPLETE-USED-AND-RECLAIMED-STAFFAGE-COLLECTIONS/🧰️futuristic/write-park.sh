#!/bin/sh
# 🏁 Writes one asset into the catalog, dates a new rendition with today's date, publishes and runs both checks: write-park.sh <folder> <slug>
K="$(cd "$(dirname "$0")/.." && pwd)"; R="$(cd "$K/../../../../../../.." && pwd)"
T2="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"
S="$R/🎓️teaching/🏛️architecture/🧍️staffage"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
F="$1"; A="$2"
cd "$R" || exit 1
python3 "$K/slot.py" python3.12 "$K/🧰️futuristic/$A.py" | cut -c1-60
python3.12 - "$S/🗂️catalog/$F/$A/🎭️styles/futuristic/🔣️.json" "$(date +%F)" <<'PY'
import sys, pathlib
p = pathlib.Path(sys.argv[1]); t = p.read_text(encoding="utf-8")
p.write_text(t.replace('"created": "2026-11-30"', f'"created": "{sys.argv[2]}"', 1), encoding="utf-8")
PY
grep -o '"created": "[0-9-]*"' "$S/🗂️catalog/$F/$A/🎭️styles/futuristic/🔣️.json"
python3 "$K/slot.py" "$BUN" "$K/publish.ts" "$A" 2>&1 | tail -1
python3 "$K/slot.py" "$BUN" "$T2/🧰️check-styles-all.ts" --style futuristic --asset "$A" 2>&1 | tail -1
python3 "$K/slot.py" "$BUN" "$T2/🧰️check-volumes.ts" --style futuristic --asset "$A" 2>&1 | tail -2
rm -rf "$K/🗑️generated/futuristic/try/$F/$A"
