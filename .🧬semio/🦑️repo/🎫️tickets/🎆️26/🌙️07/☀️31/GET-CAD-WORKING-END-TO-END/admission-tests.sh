#!/bin/sh
# 🧪️ Admission law tests of the ceiling (bun tests through repo test-file, admitted, one at a time).
T=/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END
cd /Users/ueli/Documents/semio
C="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests"
for d in 🧢️unit-ceiling 🪓️ceiling-cancel; do
  sh "$T/admit.sh" 1536 2 /Users/ueli/.local/bin/repo test-file "$C/$d/🟦️.ts" > "$T/🗑️generated/adm-$d.log" 2>&1; echo "$d exit $?" >> "$T/🗑️generated/adm-tests.log"
done
