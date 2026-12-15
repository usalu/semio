#!/bin/bash
# Runs the wfc2d workspace tests with the documented lane capacity override; retries every 3 minutes (at most 10 times) on a volume free-space refusal.
out="$1"
cd "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d" || exit 1
for attempt in $(seq 1 10); do
  SEMIO_CARGO_LANE_CAPACITY_BYTES=48000000000 timeout 5400 repo cargo --store=shared --configuration=prototype --language=en -- test --locked --no-fail-fast --workspace > "$out" 2>&1
  rc=$?
  echo "attempt $attempt rc=$rc" >> "$out.status"
  if grep -qi "free on the volume\|lane pool" "$out" && ! grep -q "test result\|^error\[" "$out"; then sleep 180; continue; fi
  echo done >> "$out.status"; exit $rc
done
echo done >> "$out.status"
