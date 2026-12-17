#!/bin/sh
# Runs the catalog check CLI (physics and the model budget) over every category, one category per process, output per category.
ROOT=/Users/ueli/Documents/semio
S="$ROOT/🎓️teaching/🏛️architecture/🧍️staffage"
OUT="$ROOT/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🗑️generated/sonnet-suites-2/check-all"
mkdir -p "$OUT"
for c in ${CATEGORIES:-houses vegetation humans animals furniture appliances objects vehicles machinery components}; do
  cd "$ROOT" && repo capacity run --memory=1500 --language=en -- repo tools exec bun -- "$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --category "$c" --no-progress --quiet > "$OUT/$c.txt" 2>&1
  echo "$c exit $?" >> "$OUT/index.txt"
done
