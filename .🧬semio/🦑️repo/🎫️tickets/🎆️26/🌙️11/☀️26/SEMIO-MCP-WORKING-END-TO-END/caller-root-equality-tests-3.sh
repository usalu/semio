#!/bin/sh
cd /Users/ueli/Documents/semio
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/🗑️generated"
L="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"
i=20
for f in \
 "$L/🏗️build/📥️caller/🧪️tests/📥️birth/🟦️.ts" \
 "$L/🏗️build/📥️caller/🧪️tests/📍️operation/🟦️.ts" \
 "$L/🏗️build/🧭️invocation/🧪️tests/🟦️.ts" \
 "$L/🏃️process/🦀️cargo/📥️dependencies/🧪️tests/✍️writer/🟦️.ts" ; do
 i=$((i+1)); [ -f "$f" ] && repo test-file "$f" > "$G/caller-root-test$i.txt" 2>&1 &
done
wait
echo finished > "$G/caller-root-done-3.txt"
