#!/bin/sh
cd /Users/ueli/Documents/semio
a=used-insulated-copper-coils
repo tools exec bun -- "🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/before-original.ts" --asset $a --quiet > ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🗑️generated/sonnet-check-perf/stack-before.txt" 2>&1
repo tools exec bun -- "🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --asset $a --quiet --workers 1 --no-progress > ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🗑️generated/sonnet-check-perf/stack-w1.txt" 2>&1
repo tools exec bun -- "🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --asset $a --quiet --workers 4 --no-progress > ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🗑️generated/sonnet-check-perf/stack-w4.txt" 2>&1
