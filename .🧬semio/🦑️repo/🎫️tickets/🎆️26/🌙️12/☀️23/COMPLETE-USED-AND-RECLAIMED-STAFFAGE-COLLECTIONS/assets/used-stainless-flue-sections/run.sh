#!/bin/zsh
# Regenerates the candidate and runs one tool through the slot limiter: ./run.sh <tool.ts> [args...]; tool "check" runs the product check.
K=/private/tmp/K
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
S="/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
C="$K/assets/used-stainless-flue-sections/🔣️.json"
cd "$T"
tool=$1; shift
if [ "$tool" = "check" ]; then python3 "$K/slot.py" $BUN "$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --file "$C" "$@"; else python3 "$K/slot.py" $BUN $tool --file "$C" "$@"; fi
