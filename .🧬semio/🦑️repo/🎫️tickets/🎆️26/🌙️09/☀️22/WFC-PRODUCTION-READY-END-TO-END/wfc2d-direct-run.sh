#!/bin/bash
# Runs the wfc2d workspace tests directly through repo cargo; resubmits every 2 minutes only on a lane-pool refusal.
out="$1"
cd "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d" || exit 1
for attempt in $(seq 1 60); do
  timeout 5400 repo cargo --store=shared --configuration=prototype --language=en -- test --locked --workspace > "$out" 2>&1
  rc=$?
  echo "attempt $attempt rc=$rc" >> "$out.status"
  if [ "$rc" = 75 ] || { [ "$rc" = 1 ] && grep -q "lane pool" "$out"; }; then sleep 120; continue; fi
  echo done >> "$out.status"; exit $rc
done
