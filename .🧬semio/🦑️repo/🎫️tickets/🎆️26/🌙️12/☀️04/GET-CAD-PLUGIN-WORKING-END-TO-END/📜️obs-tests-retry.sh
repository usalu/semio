#!/bin/sh
cd /Users/ueli/Documents/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END"
O="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/👁️observation/🧪️tests"
L="$T/🗑️generated/obs-tests.txt"
for i in 1 2 3 4 5 6 7 8; do
 repo test-file "$O/🗜️️settle-packed/🟦️.ts" "$O/🧺️scope-rows/🟦️.ts" "$O/⏳️settle-backoff/🟦️.ts" "$O/🗃️spilled-capture/🟦️.ts" "$O/🌊️owner-scale/🟦️.ts" > "$L" 2>&1
 grep -qE "^(passed|FAILED)" "$L" && break
 sleep 90
done
echo OBS-DONE >> "$L"
