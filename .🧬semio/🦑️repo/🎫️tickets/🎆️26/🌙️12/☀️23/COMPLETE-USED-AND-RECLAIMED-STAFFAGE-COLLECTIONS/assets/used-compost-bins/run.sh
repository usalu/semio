#!/bin/sh
# 🛠️ Runs one tool of the tool ticket on the candidate through the slot limiter: ./run.sh validate|sheet|2d|check|publish [args]
K="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/COMPLETE-USED-AND-RECLAIMED-STAFFAGE-COLLECTIONS"
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
S="/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
C="$K/assets/used-compost-bins/🔣️.json"
tool="$1"; shift
cd "$T" || exit 1
case "$tool" in
  validate) python3 "$K/slot.py" "$BUN" r3-validate.ts --file "$C" "$@" ;;
  sheet) python3 "$K/slot.py" "$BUN" r3-sheet.ts --file "$C" "$@" ;;
  2d) python3 "$K/slot.py" "$BUN" r3-2d.ts --file "$C" "$@" ;;
  check) python3 "$K/slot.py" "$BUN" "$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --file "$C" "$@" ;;
  publish) python3 "$K/slot.py" "$BUN" "$K/publish.ts" used-compost-bins "$@" ;;
  catalog) python3 "$K/slot.py" "$BUN" r3-validate.ts objects/used-compost-bins --catalog-only "$@" ;;
esac
