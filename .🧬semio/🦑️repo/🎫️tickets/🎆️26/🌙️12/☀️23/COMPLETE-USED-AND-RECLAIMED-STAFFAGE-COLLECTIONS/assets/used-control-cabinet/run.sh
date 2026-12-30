#!/bin/sh
# Regenerates the candidate and runs one tool on it through the slot limiter: run.sh <tool.ts> [args...]
K="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/COMPLETE-USED-AND-RECLAIMED-STAFFAGE-COLLECTIONS"
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
C="$K/assets/used-control-cabinet/🔣️.json"
python3 "$K/assets/used-control-cabinet/author-used-control-cabinet.py" | tail -1 | cut -c1-20
cd "$T" && tool="$1" && shift && python3 "$K/slot.py" "$BUN" "$tool" --file "$C" "$@"
