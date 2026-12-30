#!/bin/sh
# Regenerates the candidate and runs one tool through the slot limiter: run.sh <tool.ts> [args...]
K=/private/tmp/K
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
C="$K/assets/used-air-cooled-chiller/🔣️.json"
python3 "$K/assets/used-air-cooled-chiller/author-used-air-cooled-chiller.py" || exit 1
cd "$T" || exit 1
tool="$1"; shift
python3 "$K/slot.py" "$BUN" "$tool" --file "$C" "$@"
