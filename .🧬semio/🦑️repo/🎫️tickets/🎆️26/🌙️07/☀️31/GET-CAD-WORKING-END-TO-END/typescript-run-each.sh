#!/bin/sh
# Runs each candidate test file in its own `repo test-file` call (one file never blocks the rest); results to 🗑️generated/typescript-each/.
cd /Users/ueli/Documents/semio || exit 1
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END"
O="$T/🗑️generated/typescript-each"; mkdir -p "$O"
export SEMIO_LANGUAGE=en
i=0
while IFS= read -r f; do
  i=$((i+1)); case "$f" in *"semio-tech-cad-js-brepjs/🟦️.ts") continue;; esac
  n=$(printf '%03d' $i)
  timeout 900 repo test-file --json -- "$f" > "$O/$n.json" 2> "$O/$n.log"
  echo "$n $? $f" >> "$O/index.txt"
done < "$T/typescript-candidates.txt"
echo finished >> "$O/index.txt"
