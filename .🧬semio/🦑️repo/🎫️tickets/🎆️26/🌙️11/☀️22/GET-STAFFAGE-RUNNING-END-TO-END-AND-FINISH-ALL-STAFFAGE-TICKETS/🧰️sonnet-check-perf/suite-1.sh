#!/bin/sh
cd /Users/ueli/Documents/semio
B="repo tools exec bun --"
for a in 👤️humans/jogger 🏠️houses/stacked-box-house; do
  id=$(basename $a)
  echo "== phases $id"; $B ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️sonnet-check-perf/profile-phases.ts" "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/$a/🔣️.json" 2>&1 | tail -8
  echo "== equivalence $id"; $B ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️sonnet-check-perf/equivalence.ts" "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/$a/🔣️.json" 2>&1 | tail -5
done
for id in jogger stacked-box-house; do
  s=$(date +%s); $B "🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/before-original.ts" --asset $id > ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🗑️generated/sonnet-check-perf/before/$id.txt" 2>&1; echo "before $id elapsed $(($(date +%s)-s)) s"
done
