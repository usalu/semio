#!/bin/sh
cd /Users/ueli/Documents/semio
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/🗑️generated"
mkdir -p "$G"
L="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"
i=40
for f in \
 "$L/⚡️caching/🚀️bootstrap/🔌️nx-plugin/📤️arguments/🧪️tests/📥️native-caller/🟦️.ts" \
 "$L/🏗️build/🔧️tools/🧶️nx/📨️envelope/🧪️tests/🟦️.ts" \
 "$L/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🧊️frozen-origin/🧪️tests/🟦️.ts" \
 "$L/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🧪️tests/🏠️caller-root/🟦️.ts" \
 "$L/🏗️build/📥️caller/🧪️tests/🧷️capabilities/🟦️.ts" \
 "$L/🏗️build/📥️caller/🛰️service/🧪️tests/🟦️.ts" ; do
 i=$((i+1)); [ -f "$f" ] && repo test-file "$f" > "$G/native-root-test$i.txt" 2>&1 &
done
wait
echo finished > "$G/native-root-done.txt"
