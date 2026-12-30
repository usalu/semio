#!/bin/sh
# 📯️ Regenerates the candidate and runs one tool through the slot limiter: ./run.sh validate|sheet|2d|check|publish [args...]
set -e
HERE="$(cd "$(dirname "$0")" && pwd)"
K="$(cd "$HERE/../.." && pwd -P)"
R="$(cd "$K/../../../../../../.." && pwd -P)"
S="$R/🎓️teaching/🏛️architecture/🧍️staffage"
T="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
C="$HERE/🔣️.json"
MODE="$1"; shift
python3 "$HERE/author-used-alphorn.py" "$HERE/areas.json" > /dev/null
cd "$T"
case "$MODE" in
  validate) python3 "$K/slot.py" "$BUN" r3-validate.ts --file "$C" "$@" ;;
  sheet) python3 "$K/slot.py" "$BUN" r3-sheet.ts --file "$C" "$@" ;;
  2d) python3 "$K/slot.py" "$BUN" r3-2d.ts --file "$C" "$@" ;;
  check) python3 "$K/slot.py" "$BUN" "$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --file "$C" "$@" ;;
  publish) cd "$K" && python3 "$K/slot.py" "$BUN" "$K/publish.ts" used-alphorn ;;
esac
