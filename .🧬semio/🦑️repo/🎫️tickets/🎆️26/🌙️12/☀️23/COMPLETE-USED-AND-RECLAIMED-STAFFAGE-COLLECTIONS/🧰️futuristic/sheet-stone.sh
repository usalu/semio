#!/bin/sh
# 🖼 Previews one published futuristic rendition and keeps only its contact sheet: sheet-stone.sh <slug> <scale> [name] [extra preview flags]; with a name the sheet becomes <name>-<slug>.png
K="$(cd "$(dirname "$0")/.." && pwd)"; R="$(cd "$K/../../../../../../.." && pwd)"
T2="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
A="$1"; N="$2"; NAME="$3"; G="$K/🗑️generated/futuristic"
[ $# -ge 3 ] && shift 3 || shift 2
cd "$R" && python3 "$K/slot.py" "$BUN" "$T2/🧰️styled-model-preview.ts" --asset "$A" --style futuristic --scale "$N" --out "$G" "$@" 2>&1 | grep -E "==|validators|envelope|silhouette|rror" | cut -c1-330
[ -n "$NAME" ] && mv "$G/futuristic/$A-s$N-contact.png" "$G/futuristic/$NAME-$A.png"
find "$G/futuristic" -type f -name "$A-s$N-*" ! -name "*-contact.png" -delete
ls "$G/futuristic" | grep "$A"
