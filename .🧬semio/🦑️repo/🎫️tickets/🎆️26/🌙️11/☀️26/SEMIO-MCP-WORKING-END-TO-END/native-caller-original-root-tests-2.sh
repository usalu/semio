#!/bin/sh
cd /Users/ueli/Documents/semio
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/🗑️generated"
mkdir -p "$G"
L="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"
i=50
for f in \
 "$L/🏗️build/📥️caller/🧪️tests/🧊️original-root/🟦️.ts" \
 "$L/⚡️caching/📖️texts/🧪️tests/🟦️.ts" \
 "$L/🏃️process/🧭️routing/🚪️entrypoint/🧪️tests/🟦️.ts" \
 "$L/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🧊️frozen-origin/🧪️tests/🟦️.ts" \
 "$L/🏗️build/📥️caller/🛰️service/🧪️tests/🟦️.ts" \
 "$L/🏗️build/📥️caller/🧪️tests/🧷️capabilities/🟦️.ts" ; do
 i=$((i+1)); [ -f "$f" ] && repo test-file "$f" > "$G/native-root-test$i.txt" 2>&1 &
done
wait
echo finished > "$G/native-root-done2.txt"
