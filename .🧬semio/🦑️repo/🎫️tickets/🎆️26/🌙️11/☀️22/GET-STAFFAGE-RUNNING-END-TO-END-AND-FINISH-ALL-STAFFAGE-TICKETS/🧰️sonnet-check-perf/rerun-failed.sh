#!/bin/sh
# re-run of the three assets that failed: pooled (4 workers wanted) under a 900 MB pool budget; peak RSS per asset in rerun.err
cd /Users/ueli/Documents/semio
: > ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🗑️generated/sonnet-check-perf/catalog/rerun.txt"; : > ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🗑️generated/sonnet-check-perf/catalog/rerun.err"
for a in vacuum-cleaner mobility-scooter-user used-insulated-copper-coils; do
  s=$(date +%s)
  /usr/bin/time -l repo tools exec bun -- "🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --asset $a --quiet --workers 4 --memory-mb 900 --no-progress >> ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🗑️generated/sonnet-check-perf/catalog/rerun.txt" 2>> ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🗑️generated/sonnet-check-perf/catalog/rerun.err"
  echo "$a exit $? wall $(($(date +%s)-s)) s" >> ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🗑️generated/sonnet-check-perf/catalog/rerun.txt"
done
echo "exit 0" >> ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🗑️generated/sonnet-check-perf/catalog/rerun.txt"
