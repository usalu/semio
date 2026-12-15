#!/bin/sh
cd "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d" || exit 1
G="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️22/WFC-PRODUCTION-READY-END-TO-END/🗑️generated"
rm -f "$G/w4.rc"
n=0
while [ $n -lt 72 ]; do
  /private/tmp/claude-501/wfc-build-lock.sh env SEMIO_CARGO_LANE_CAPACITY_BYTES=48000000000 repo cargo --parallelism=1 --store=shared --configuration=prototype --language=en -- test --locked --workspace --exclude semio-s-artifact-wfc-3d-tests --no-fail-fast --message-format=json > "$G/w4.json" 2> "$G/w4.err"
  rc=$?
  { [ $rc -eq 0 ] || [ $rc -eq 101 ]; } && break
  if [ $rc -eq 2 ] || [ $rc -eq 75 ] || grep -aqi "not enough free memory\|capacity" "$G/w4.err"; then n=$((n+1)); sleep 300; else break; fi
done
echo "rc=$rc" > "$G/w4.rc"
