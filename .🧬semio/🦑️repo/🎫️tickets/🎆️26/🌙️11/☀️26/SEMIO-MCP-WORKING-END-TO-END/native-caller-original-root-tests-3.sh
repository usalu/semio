#!/bin/sh
cd /Users/ueli/Documents/semio
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/🗑️generated"
L="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"
i=60
for f in \
 "$L/🏗️build/📥️caller/🧪️tests/🏭️nx-executor/🟦️.ts" \
 "$L/🏗️build/📥️caller/🧪️tests/🧊️original-root/🟦️.ts" \
 "$L/⚡️caching/📖️texts/🧪️tests/🟦️.ts" \
 "$L/🏃️process/🧭️routing/🚪️entrypoint/🧪️tests/🟦️.ts" \
 "$L/🏗️build/🔧️tools/🧶️nx/📨️envelope/🧪️tests/🟦️.ts" \
 "$L/🏗️build/📥️caller/🧪️tests/🧷️capabilities/🟦️.ts" ; do
 i=$((i+1)); repo test-file "$f" > "$G/native-root-test$i.txt" 2>&1 &
done
wait
echo finished > "$G/native-root-done3.txt"
