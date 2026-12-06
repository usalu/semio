#!/bin/bash
cd /Users/ueli/Documents/semio
O="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/🗑️generated"; mkdir -p "$O"
L="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"
F=("$L/🏗️build/🕸️graph/📥️load/💾️owner-checkpoint/🧪️tests/🌱️sibling/🟦️.ts" "$L/🏗️build/🕸️graph/📥️load/💾️owner-checkpoint/🧪️tests/🟦️.ts" "$L/🏗️build/🕸️graph/📥️load/♻️owner-recycle/🧪️tests/🟦️.ts")
LRU=$(find "$L/⚡️caching" -path "*🧪️tests/♻️lru/🟦️.ts" | head -1)
F+=("$LRU")
i=0
for f in "${F[@]}"; do
  i=$((i+1))
  until repo test-file "$f" > "$O/rt-$i.txt" 2>&1; ec=$?; ! grep -q "not run\|NOT RUN" "$O/rt-$i.txt"; do sleep 30; done
  echo "FILE $i EXIT=$ec $f" >> "$O/rt-summary.txt"
done
echo DONE >> "$O/rt-summary.txt"
