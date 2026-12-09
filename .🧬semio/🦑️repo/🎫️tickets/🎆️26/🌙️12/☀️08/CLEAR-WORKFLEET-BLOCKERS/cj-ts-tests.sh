#!/bin/zsh
cd /Users/ueli/Documents/semio
H="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity"
for d in "🛤️light-lane" "🛠️install-priority" "🚑️priority" "🧾️blockers" "📌️policy"; do
 f="$H/🧪️tests/$d/🟦️.ts"; [ -f "$f" ] || continue
 echo "=== $d" >> ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS/🗑️generated/cj/ts.log"
 SEMIO_LANGUAGE=en repo test-file "$f" >> ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS/🗑️generated/cj/ts.log" 2>&1
 echo "exit $?" >> ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS/🗑️generated/cj/ts.log"
done
echo ALLDONE >> ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS/🗑️generated/cj/ts.log"
