#!/bin/zsh
# 🧪️ The check CLI with 33 samples per clip for the six re-landed people: logs go to the generated folder of the lane.
R=/Users/ueli/Documents/semio; S="$R/🎓️teaching/🏛️architecture/🧍️staffage"
O="${0:A:h}/🗑️generated/sonnet-refit-land"
for a in construction-worker-with-shovel person-sweeping sunbather-on-towel waiter-with-tray worker-with-jackhammer cyclist; do
  (cd "$R" && repo capacity run --memory=1500 --language=en -- repo tools exec bun -- "$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --asset "$a" --samples 33) > "$O/$a.txt" 2>&1
  echo "$a exit $?"
done
