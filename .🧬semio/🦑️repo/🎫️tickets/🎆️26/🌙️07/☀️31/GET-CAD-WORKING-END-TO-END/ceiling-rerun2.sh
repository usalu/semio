#!/bin/sh
cd /Users/ueli/Documents/semio
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END"
until grep -aq "^exit" "$T/🗑️generated/ceiling5-sync.log" 2>/dev/null; do sleep 5; done
sh "$T/admit.sh" 1536 2 /Users/ueli/.local/bin/repo test-file "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🧢️unit-ceiling/🟦️.ts" > "$T/🗑️generated/ceiling4-unit-ceiling.log" 2>&1; echo exit $? >> "$T/🗑️generated/ceiling4-unit-ceiling.log"
