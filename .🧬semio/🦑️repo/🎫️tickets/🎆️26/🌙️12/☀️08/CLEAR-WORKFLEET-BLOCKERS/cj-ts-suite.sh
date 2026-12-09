#!/bin/zsh
cd /Users/ueli/Documents/semio
H="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests"
out="${1:-.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS/🗑️generated/cj/ts-suite.log}"
: > "$out"
for d in "🚦️starvation" "🚦️starvation/🌊️interactive-stream" "🚦️starvation/🪨️unachievable-head" "🚧️head-of-line" "🪑️head-yield" "🧊️retained-bound" "🍽️starved-minimum" "🛋️reserve" "🪂️backfill" "🪂️allowance-backfill" "🪂️easy-backfill" "🛠️install-priority" "⛓️hold-and-wait" "🛤️light-lane" "🎰️run-slots"; do
 f="$H/$d/🟦️.ts"; [ -f "$f" ] || continue
 echo "=== $d" >> "$out"
 SEMIO_LANGUAGE=en repo test-file "$f" 2>&1 | grep -E "^(passed|FAILED)|pass$|fail$| error" >> "$out"
done
echo ALLDONE >> "$out"
