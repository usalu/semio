#!/bin/sh
# usage: run.sh <tool.ts> [args...] : regenerates nothing, runs one tool on the candidate through the slot limiter
K="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/COMPLETE-USED-AND-RECLAIMED-STAFFAGE-COLLECTIONS"
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
C="$K/assets/used-picket-playground-fence/🔣️.json"
tool="$1"; shift
cd "$T" && python3 "$K/slot.py" "$BUN" "$tool" --file "$C" "$@"
