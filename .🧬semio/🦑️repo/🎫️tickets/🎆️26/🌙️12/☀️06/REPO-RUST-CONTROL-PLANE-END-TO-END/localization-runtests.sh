#!/bin/sh
cd "/Users/ueli/Documents/semio"
n=0
while read -r f; do
  n=$((n+1)); log="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/REPO-RUST-CONTROL-PLANE-END-TO-END/🗑️generated/bunlogs/$n.log"
  echo "$f" > "$log"; timeout 150 "/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun" test "$PWD/$f" >> "$log" 2>&1; echo "exit $?" >> "$log"
done < "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/REPO-RUST-CONTROL-PLANE-END-TO-END/🗑️generated/bun-tests.txt"
echo finished > "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/REPO-RUST-CONTROL-PLANE-END-TO-END/🗑️generated/bunlogs/done"
