#!/bin/sh
cd /Users/ueli/Documents/semio
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🗑️generated/fable-check-fixes"
tag=$1; shift
for a in "$@"; do
  repo capacity run --memory=1200 --language=en -- repo tools exec bun -- "🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --asset "$a" > "$G/check-$a-$tag.txt" 2>&1
  echo "$a exit $?" >> "$G/check-$tag.done"
done
