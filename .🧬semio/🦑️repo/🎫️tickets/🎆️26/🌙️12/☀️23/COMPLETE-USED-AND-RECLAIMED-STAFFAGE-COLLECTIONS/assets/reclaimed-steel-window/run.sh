#!/bin/bash
# [DEBUG] helper: regenerate the candidate and run one tool through the slot limiter; arguments are passed to the tool
K="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/COMPLETE-USED-AND-RECLAIMED-STAFFAGE-COLLECTIONS"
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
C="$K/assets/reclaimed-steel-window/🔣️.json"
python3 "$K/assets/reclaimed-steel-window/author-reclaimed-steel-window.py" > /dev/null || exit 1
cd "$T" && tool="$1" && shift && python3 "$K/slot.py" "$BUN" "$tool" --file "$C" "$@"
