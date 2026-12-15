#!/bin/bash
# Runs the wfc2d workspace tests with the lane override; retries after 60 s on capacity, lane or launcher infrastructure failures.
out="$1"
cd "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d" || exit 1
for attempt in $(seq 1 200); do
  SEMIO_CARGO_LANE_CAPACITY_BYTES=48000000000 timeout 7200 repo cargo --parallelism=1 --store=shared --configuration=prototype --language=en -- test --locked --no-fail-fast --workspace > "$out" 2>&1
  rc=$?
  echo "attempt $attempt rc=$rc" >> "$out.status"
  if [ "$rc" = 75 ] || { [ "$rc" != 0 ] && grep -qiE "lane pool|capacity|launcher|cannot open a lane|free on the volume" "$out" && ! grep -qE "test result|^error\[" "$out"; }; then sleep 60; continue; fi
  echo done >> "$out.status"; exit $rc
done
