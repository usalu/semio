#!/bin/sh
# 🚶️ Plays the quiz matrix on the dev page, one browser at a time: sh run-flows.sh <tag> <viewport...>
cd "$(dirname "$0")/../../../../../../../.." || exit 1
R=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️23/ARCHITECTURE-COURSE-REDEPLOY-READINESS/ui"
tag=$1; shift
for vp in "$@"; do
  for combo in ${COMBOS:-physics:easy physics:hard heating:expert ventilation:medium parametric-design:medium grasshopper-data:medium excel-workbook:medium demand:hard bim-concepts:medium}; do
    quiz=${combo%%:*}; ch=${combo##*:}
    echo "== $vp $quiz $ch"
    TOP=40 timeout 420 node "$R/flow.mjs" "$vp" "$quiz" "$ch" "$tag" 2>&1 | grep -v "target<44" | head -60
  done
done
