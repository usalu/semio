#!/bin/sh
cd /Users/ueli/Documents/semio
T=/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END
C="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests"
rm -f "$T/🗑️generated/ceiling2.status"
for d in 🧢️unit-ceiling 🪓️ceiling-cancel 🚛️beyond-host 📈️growth; do
  n=0
  while :; do
    sh "$T/admit.sh" 1536 2 /Users/ueli/.local/bin/repo test-file "$C/$d/🟦️.ts" > "$T/🗑️generated/ceiling2-$d.log" 2>&1; code=$?
    grep -q 'SyntaxError: Export named\|Cannot find module' "$T/🗑️generated/ceiling2-$d.log" && [ $n -lt 15 ] && { n=$((n+1)); sleep 60; continue; }
    break
  done
  echo "$d exit $code tries $n" >> "$T/🗑️generated/ceiling2.status"
done
echo done >> "$T/🗑️generated/ceiling2.status"
