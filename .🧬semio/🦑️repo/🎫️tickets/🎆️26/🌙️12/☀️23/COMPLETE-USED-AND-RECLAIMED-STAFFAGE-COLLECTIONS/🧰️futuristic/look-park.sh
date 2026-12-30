#!/bin/sh
# 🔭 Previews one asset of the dry-run folder: look-park.sh <folder> <slug> <scale> [extra preview flags]
K="$(cd "$(dirname "$0")/.." && pwd)"; R="$(cd "$K/../../../../../../.." && pwd)"
T2="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
F="$1"; A="$2"; N="$3"; shift 3
cd "$R" && python3.12 "$K/🧰️futuristic/preview-park.py" --asset "$A" --style futuristic --scale "$N" --out "$K/🗑️generated/futuristic" --rendition "$K/🗑️generated/futuristic/try/$F/$A/🎭️styles/futuristic/🔣️.json" "$@" 2>&1 | grep -v -E "^written|^$" | tail -14
