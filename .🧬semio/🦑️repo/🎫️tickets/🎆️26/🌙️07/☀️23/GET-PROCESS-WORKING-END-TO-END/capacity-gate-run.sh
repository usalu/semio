#!/bin/sh
cd "$(dirname "$0")/../../../../../../.." || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"
H="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests"
out="$T/🗑️generated/gate-sequential.txt";: > "$out"
for f in 🚦️starvation/🟦️.ts 🚦️starvation/🌊️interactive-stream/🟦️.ts 🚦️starvation/🪨️unachievable-head/🟦️.ts 🪂️backfill/🟦️.ts 🚑️priority/🟦️.ts 🔼️upgrade/🟦️.ts 🧾️blockers/🟦️.ts 🌤️followup/🟦️.ts 🤲️lend/🟦️.ts; do
 repo test-file "$H/$f" >> "$out" 2>&1; echo "EXIT $? $f" >> "$out"
done
echo DONE >> "$out"
