#!/bin/sh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️22/WFC-PRODUCTION-READY-END-TO-END"
G="$T/🗑️generated/graph-fill-delta"
mkdir -p "$G"
cd "/Users/ueli/Documents/semio" || exit 1
for crate in semio-s-artifact-wfc-2d semio-s-artifact-wfc-3d; do
  n=0
  rc=1
  while [ $n -lt 24 ]; do
    /private/tmp/claude-501/wfc-build-lock.sh env SEMIO_CARGO_LANE_CAPACITY_BYTES=48000000000 repo cargo --parallelism=1 --store=shared --configuration=prototype --language=en -- test --locked -p "$crate" > "$G/$crate.out" 2> "$G/$crate.err"
    rc=$?
    [ $rc -eq 0 ] && break
    if [ $rc -eq 2 ] || [ $rc -eq 75 ] || grep -aqi "not enough free memory" "$G/$crate.out" "$G/$crate.err"; then n=$((n+1)); sleep 600; continue; fi
    mine=$(grep -a -e '-->' "$G/$crate.out" "$G/$crate.err" | grep -a -c -e '◻️2d' -e '🧊️3d' -e 'wfc/🧪️tests')
    if grep -aq "^error" "$G/$crate.out" "$G/$crate.err" && [ "$mine" = 0 ]; then n=$((n+1)); sleep 600; continue; fi
    break
  done
  echo "$crate rc=$rc tries=$n" >> "$G/summary.txt"
done
echo done >> "$G/summary.txt"
