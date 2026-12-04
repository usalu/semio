#!/bin/sh
cd /Users/ueli/Documents/semio
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/🗑️generated"
L="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"
i=10
for f in \
 "$L/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🧊️frozen-origin/🧪️tests/🟦️.ts" \
 "$L/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🧪️tests/🏠️caller-root/🟦️.ts" \
 "$L/🏗️build/🔧️tools/🧶️nx/📨️envelope/🧪️tests/🟦️.ts" \
 "$L/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🧪️tests/🟦️.ts" ; do
 i=$((i+1)); repo test-file "$f" > "$G/caller-root-test$i.txt" 2>&1 &
done
wait
echo finished > "$G/caller-root-done-2.txt"
