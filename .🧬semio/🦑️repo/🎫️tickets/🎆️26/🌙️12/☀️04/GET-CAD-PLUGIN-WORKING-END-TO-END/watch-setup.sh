#!/usr/bin/env bash
cd /Users/ueli/Documents/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END"
B='🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🐚️.sh'
until grep -q '^EXIT=' "$T/🗑️generated/bootstrap-setup11.log" 2>/dev/null; do sleep 10; done
n=12
while :; do
  code=$(grep '^EXIT=' "$T/🗑️generated/bootstrap-setup$((n-1)).log" | tail -1 | cut -d= -f2)
  [ "$code" = 0 ] && { echo "DONE setup$((n-1))"; exit 0; }
  [ $n -gt 20 ] && { echo "GAVE UP"; exit 1; }
  bash "$B" setup > "$T/🗑️generated/bootstrap-setup$n.log" 2>&1; echo EXIT=$? >> "$T/🗑️generated/bootstrap-setup$n.log"
  n=$((n+1))
done
