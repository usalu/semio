#!/bin/sh
# sequential full checks of the assets given as arguments, each to its own file
S="🎓️teaching/🏛️architecture/🧍️staffage"
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️15/FINISH-STAFFAGE-END-TO-END/🗑️generated/b07"
for a in "$@"; do
  repo tools exec --light bun -- "$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --asset "$a" --no-progress > "$G/check-$a.txt" 2>&1
  echo "exit $?" >> "$G/check-$a.txt"
done
