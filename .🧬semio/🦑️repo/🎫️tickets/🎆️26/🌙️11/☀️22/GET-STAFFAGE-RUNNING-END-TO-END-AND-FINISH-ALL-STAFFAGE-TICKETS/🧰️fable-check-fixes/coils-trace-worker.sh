#!/bin/sh
# The copper coils instant that overflows the stack, in a worker thread and with the check CLI at one and at four workers.
cd /Users/ueli/Documents/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS"
G="$T/🗑️generated/fable-check-fixes"
F="${1:-🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🧱️components/used-insulated-copper-coils/🔣️.json}"
tag=${2:-base}
repo tools exec bun -- "$T/🧰️fable-check-fixes/stack-trace-worker.ts" "$F" pose reinstalled > "$G/trace-$tag-worker-reinstalled.txt" 2>&1
repo tools exec bun -- "🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --file "$F" --quiet --no-progress --workers 4 > "$G/coils-$tag-w4.txt" 2>&1
echo "worker trace $tag done" >> "$G/prove.log"
