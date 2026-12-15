#!/bin/sh
# usage: catalog-assets.sh <name> <asset-id>...   one single-worker check per asset, output appended to catalog/<name>.txt
cd /Users/ueli/Documents/semio
n=$1; shift
s=$(date +%s)
: > ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🗑️generated/sonnet-check-perf/catalog/$n.txt"; : > ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🗑️generated/sonnet-check-perf/catalog/$n.err"
for a in "$@"; do
  /usr/bin/time -l repo tools exec bun -- "🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --asset $a --quiet --workers 1 --memory-mb 900 --no-progress >> ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🗑️generated/sonnet-check-perf/catalog/$n.txt" 2>> ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🗑️generated/sonnet-check-perf/catalog/$n.err"
done
echo "exit $? wall $(($(date +%s)-s)) s" >> ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🗑️generated/sonnet-check-perf/catalog/$n.txt"
