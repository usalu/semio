#!/usr/bin/env bash
cd /Users/ueli/Documents/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END"; B='🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🐚️.sh'
n=40
while [ $n -le 46 ]; do
  L="$T/🗑️generated/bootstrap-setup$n.log"
  bash "$B" setup > "$L" 2>&1; c=$?
  echo "EXIT=$c" >> "$L"
  [ $c = 0 ] && break
  grep -q "exceeds its source limit\|error\[E\|could not compile" "$L" && break
  n=$((n+1))
done
echo "FINISHED n=$n" >> "$T/🗑️generated/done2.log"
