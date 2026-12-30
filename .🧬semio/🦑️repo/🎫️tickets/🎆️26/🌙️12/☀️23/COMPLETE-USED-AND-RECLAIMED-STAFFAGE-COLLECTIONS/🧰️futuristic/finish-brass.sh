#!/bin/sh
# 🏁 Writes one objects asset into the catalog, dates it, publishes and checks it: finish-brass.sh <slug>
K="$(cd "$(dirname "$0")/.." && pwd)"; R="$(cd "$K/../../../../../../.." && pwd)"
T2="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"
S="$R/🎓️teaching/🏛️architecture/🧍️staffage"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
A="$1"; G="$K/🗑️generated/futuristic"; F="$S/🗂️catalog/🪑️objects/$A/🎭️styles/futuristic/🔣️.json"
cd "$R" || exit 1
python3 "$K/slot.py" python3.12 "$K/🧰️futuristic/$A.py" | cut -c1-60
python3.12 - "$F" "$(date +%Y-%m-%d)" <<'PY'
import sys, pathlib
p = pathlib.Path(sys.argv[1]); t = p.read_text(encoding="utf-8")
p.write_text(t.replace('"created": "2026-11-30"', '"created": "%s"' % sys.argv[2], 1), encoding="utf-8")
PY
grep -o '"created": "[0-9-]*"' "$F"
python3 "$K/slot.py" "$BUN" "$K/publish.ts" "$A" 2>&1 | tail -3
python3 "$K/slot.py" "$BUN" "$T2/🧰️check-styles-all.ts" --style futuristic --asset "$A" 2>&1 | tail -4
python3 "$K/slot.py" "$BUN" "$T2/🧰️check-volumes.ts" --style futuristic --asset "$A" 2>&1 | tail -4
rm -rf "$G/try-brass/🪑️objects/$A"; find "$G/try-brass" -type f -name "$A-s*" -delete
