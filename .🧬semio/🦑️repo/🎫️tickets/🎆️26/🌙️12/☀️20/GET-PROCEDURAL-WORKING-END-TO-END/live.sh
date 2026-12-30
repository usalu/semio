#!/bin/bash
# 📮️ Sends the script on stdin to live-driver.mjs and prints its result: live.sh <name>; refuses above 2.7 GB of swap.
cd "$(dirname "$0")/🗑️generated/live/in" || exit 1
used=$(sysctl -n vm.swapusage | sed -E 's/.*used = ([0-9]+).*/\1/')
[ "$used" -lt 2700 ] || { echo "SWAP $used MB: stop"; exit 3; }
rm -f "$1.js.out"; cat > "$1.tmp" && mv "$1.tmp" "$1.js"
for i in $(seq 1 360); do [ -f "$1.js.out" ] && { cat "$1.js.out"; exit 0; }; sleep 0.5; done
echo "no answer yet"
