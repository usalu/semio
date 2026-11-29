#!/bin/sh
cd /Users/ueli/Documents/semio
export SEMIO_LANGUAGE=en
i=0
for f in "✏️s/🔌️plugins/📐️cad/⚙️engine/🏗️construction/🧪️tests/🔬️unit/🟦️.ts" "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🔬️formats/🟦️.ts" "✏️s/🔌️plugins/📐️cad/🧩️extensions/🏢️aec-building/🧪️tests/🧪️semio-tech-cad-js-module-aec-building/🟦️.ts" "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📎️references/🧪️tests/🟦️.ts"; do
  i=$((i+1)); timeout 900 repo test-file --json -- "$f" > "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END/🗑️generated/stubs-ts-$i.json" 2> "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END/🗑️generated/stubs-ts-$i.log"; echo "$i $? $f" >> "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END/🗑️generated/stubs-ts-index.txt"
done
echo finished >> "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END/🗑️generated/stubs-ts-index.txt"
