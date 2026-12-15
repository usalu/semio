#!/bin/zsh
cd /Users/ueli/Documents/semio || exit 2
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS/🗑️generated/fly82"
M="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree"
for run in 3 4; do
 for f in "$M/🔁️replica/🧷️sidecars/🕸️mesh/🧪️tests/🟦️.ts" "$M/🩺️attest/🧪️tests/🟦️.ts" "$M/🔁️replica/🧪️tests/🟦️.ts" "$M/🔁️replica/🧪️tests/♻️retirement-lift.ts" "$M/🔁️replica/🧪️tests/🚷️retired-puts.ts" "$M/🔁️replica/🧪️tests/🧭️rebaseline.ts" "$M/🎣️tiers/🧪️tests/🟦️.ts" "$M/🗜️compaction/🧪️tests/🟦️.ts"; do
  SEMIO_LANGUAGE=en repo test-file "$f" > "$G/ts-last.txt" 2>&1
  echo "run$run $(basename $(dirname $(dirname $f))) $(basename $f) $(/usr/bin/grep -E '^ *[0-9]+ (pass|fail)$' "$G/ts-last.txt" | tr -s ' \n' ' ')" >> "$G/ts.status"
  /usr/bin/grep -q '^(fail)' "$G/ts-last.txt" && cp "$G/ts-last.txt" "$G/ts-fail-run$run-$(basename $(dirname $(dirname $f))).txt"
 done
done
echo DONE >> "$G/ts.status"
