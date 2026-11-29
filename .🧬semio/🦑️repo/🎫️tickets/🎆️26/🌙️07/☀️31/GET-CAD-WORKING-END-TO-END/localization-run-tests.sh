#!/bin/sh
cd /Users/ueli/Documents/semio || exit 1
export SEMIO_LANGUAGE=en
O="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END/🗑️generated/localization-ts"; rm -rf "$O"; mkdir -p "$O"; : > "$O/index.txt"
i=0
for f in \
 "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🗿️artifact/🟦️.ts" \
 "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📺️renderer/🟦️.tsx" \
 "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🎰️stately/🟦️.ts" \
 "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🎬️actions/🟦️.ts" \
 "✏️s/🧑‍💻dev/📐️cad/🧪️tests/🔮️spatial-kernel/📐️geometry/🟦️.ts" \
 "✏️s/🧑‍💻dev/📐️cad/🧪️tests/🔬️layering/🟦️.ts" ; do
  i=$((i+1)); n=$(printf '%03d' $i)
  timeout 1200 repo test-file --json -- "$f" > "$O/$n.json" 2> "$O/$n.log"
  echo "$n $? $f" >> "$O/index.txt"
done
echo finished >> "$O/index.txt"
