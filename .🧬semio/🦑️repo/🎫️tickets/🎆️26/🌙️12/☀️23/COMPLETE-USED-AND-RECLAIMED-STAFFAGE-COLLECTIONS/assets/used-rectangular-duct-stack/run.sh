#!/bin/sh
# 🔁 Regenerates the candidate and runs one r3 tool on it through the slot limiter: ./run.sh <tool.ts> [args...]
K="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/COMPLETE-USED-AND-RECLAIMED-STAFFAGE-COLLECTIONS"
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
python3 "$K/assets/used-rectangular-duct-stack/author-used-rectangular-duct-stack.py" >/dev/null || exit 1
cd "$T" || exit 1
tool="$1"; shift
python3 "$K/slot.py" "$BUN" "$tool" --file "$K/assets/used-rectangular-duct-stack/🔣️.json" "$@"
