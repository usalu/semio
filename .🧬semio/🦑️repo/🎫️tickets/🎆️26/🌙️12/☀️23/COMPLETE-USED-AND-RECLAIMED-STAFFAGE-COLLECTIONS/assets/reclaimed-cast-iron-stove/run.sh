#!/bin/sh
# Regenerates the candidate and runs one proof tool through the slot limiter: run.sh gen | v [args] | sheet [args] | 2d [args] | check | publish | catalog
K=/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/COMPLETE-USED-AND-RECLAIMED-STAFFAGE-COLLECTIONS
T=/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE
S=/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage
SLUG=reclaimed-cast-iron-stove
C="$K/assets/$SLUG/🔣️.json"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
cmd=$1; shift
cd "$T" || exit 1
case $cmd in
  gen) python3 "$K/assets/$SLUG/author-$SLUG.py" | tail -3 ;;
  v) python3 "$K/slot.py" "$BUN" r3-validate.ts --file "$C" "$@" ;;
  sheet) python3 "$K/slot.py" "$BUN" r3-sheet.ts --file "$C" "$@" ;;
  2d) python3 "$K/slot.py" "$BUN" r3-2d.ts --file "$C" "$@" ;;
  check) python3 "$K/slot.py" "$BUN" "$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --file "$C" ;;
  publish) python3 "$K/slot.py" "$BUN" "$K/publish.ts" "$SLUG" ;;
  catalog) python3 "$K/slot.py" "$BUN" r3-validate.ts "components/$SLUG" --catalog-only ;;
esac
