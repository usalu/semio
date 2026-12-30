#!/bin/sh
# Regenerates the candidate and runs one tool through the slot limiter: run.sh <tool.ts> [args]
set -e
K="/private/tmp/K"
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
A="$K/assets/used-ceiling-cassette-fan-coil"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
python3 "$A/author-used-ceiling-cassette-fan-coil.py" > "$A/gen.log" 2>&1 || { tail -5 "$A/gen.log"; exit 1; }
cd "$T"
tool="$1"; shift
python3 "$K/slot.py" "$BUN" "$tool" --file "$A/🔣️.json" "$@"
