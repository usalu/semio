#!/bin/bash
# Waits for the capped wfc2d-lane-run.sh to end, then retries the same override run every 3 minutes with no attempt cap, under an overall 7200 s limit.
out="$1"
deadline=$(( $(date +%s) + 7200 ))
while pgrep -f "wfc2d-lane-run.sh" >/dev/null; do sleep 20; done
if grep -q "test result" "$out" 2>/dev/null; then echo done-forever >> "$out.status"; exit 0; fi
cd "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d" || exit 1
while [ "$(date +%s)" -lt "$deadline" ]; do
  left=$(( deadline - $(date +%s) ))
  SEMIO_CARGO_LANE_CAPACITY_BYTES=48000000000 timeout "$left" repo cargo --store=shared --configuration=prototype --language=en -- test --locked --no-fail-fast --workspace > "$out" 2>&1
  rc=$?
  echo "forever rc=$rc" >> "$out.status"
  if grep -qi "free on the volume\|lane pool" "$out" && ! grep -q "test result\|^error\[" "$out"; then sleep 180; continue; fi
  echo done-forever >> "$out.status"; exit $rc
done
echo done-forever >> "$out.status"
