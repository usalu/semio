#!/bin/zsh
# Runs one tool of the tool ticket on the candidate through the slot limiter: ./run.sh <tool.ts> [args...]
K=/private/tmp/K
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
C="$K/assets/reclaimed-panel-door/🔣️.json"
cd "$T" && python3 "$K/slot.py" $BUN "$@" --file "$C"
