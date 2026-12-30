#!/bin/sh
# 🔭 Dry-runs one asset script and previews scales: try-brass.sh <slug> "<scales>" [extra preview flags]
K="$(cd "$(dirname "$0")/.." && pwd)"; R="$(cd "$K/../../../../../../.." && pwd)"
T2="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
A="$1"; NS="$2"; shift 2
G="$K/🗑️generated/futuristic/try-brass"
cd "$R" || exit 1
STAFFAGE_STYLE_OUT="$G" python3 "$K/slot.py" python3.12 "$K/🧰️futuristic/$A.py" 2>&1 | tail -8 || exit 1
for N in $NS; do
python3 "$K/slot.py" "$BUN" "$T2/🧰️styled-model-preview.ts" --asset "$A" --style futuristic --scale "$N" --out "$G" --rendition "$G/🪑️objects/$A/🎭️styles/futuristic/🔣️.json" "$@" 2>&1 | grep -v -E "^$" | tail -12
done
