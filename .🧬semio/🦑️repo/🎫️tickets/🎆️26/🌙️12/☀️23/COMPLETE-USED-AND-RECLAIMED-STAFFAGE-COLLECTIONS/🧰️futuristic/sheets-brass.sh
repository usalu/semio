#!/bin/sh
# 🖼 Renders contact sheets of a published asset and keeps only them: sheets-brass.sh <slug> scales "<N …>" | pose <id> | clip <id> <t>
K="$(cd "$(dirname "$0")/.." && pwd)"; R="$(cd "$K/../../../../../../.." && pwd)"
T2="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
A="$1"; G="$K/🗑️generated/futuristic"
cd "$R" || exit 1
P() { python3 "$K/slot.py" "$BUN" "$T2/🧰️styled-model-preview.ts" --asset "$A" --style futuristic --out "$G" "$@" 2>&1 | grep -E "==|validators|envelope pose|silhouette" | grep -v -E "validators.*: ok$" | cut -c1-260; }
case "$2" in
  pose) P --scale 50 --pose "$3"; mv "$G/futuristic/$A-s50-contact.png" "$G/futuristic/pose-$A.png" ;;
  clip) P --scale 50 --clip "$3" --t "$4"; mv "$G/futuristic/$A-s50-contact.png" "$G/futuristic/clip-$A.png" ;;
  scales) for n in $3; do P --scale $n; done ;;
esac
find "$G/futuristic" -type f -name "$A-s*" ! -name "*-contact.png" -delete
ls "$G/futuristic" | grep "$A"
