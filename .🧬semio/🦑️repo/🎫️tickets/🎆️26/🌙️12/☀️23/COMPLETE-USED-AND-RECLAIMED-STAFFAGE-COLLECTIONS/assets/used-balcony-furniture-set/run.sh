#!/bin/sh
# Runs one staffage tool on the candidate through the slot limiter: sh run.sh validate|sheet|2d|check|publish [args]
R=/Users/ueli/Documents/semio
K=/private/tmp/K
T="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
S="$R/🎓️teaching/🏛️architecture/🧍️staffage"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
C="$K/assets/used-balcony-furniture-set/🔣️.json"
tool=$1; shift
cd "$T" || exit 2
case $tool in
  validate) python3 "$K/slot.py" "$BUN" r3-validate.ts --file "$C" "$@" ;;
  sheet) python3 "$K/slot.py" "$BUN" r3-sheet.ts --file "$C" "$@" ;;
  2d) python3 "$K/slot.py" "$BUN" r3-2d.ts --file "$C" "$@" ;;
  check) python3 "$K/slot.py" "$BUN" "$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --file "$C" "$@" ;;
  publish) python3 "$K/slot.py" "$BUN" "$K/publish.ts" used-balcony-furniture-set ;;
  catalog) python3 "$K/slot.py" "$BUN" r3-validate.ts objects/used-balcony-furniture-set --catalog-only ;;
esac
