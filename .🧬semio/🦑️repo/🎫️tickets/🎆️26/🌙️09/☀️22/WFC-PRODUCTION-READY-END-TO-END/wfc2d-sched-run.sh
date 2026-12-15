#!/bin/bash
# Submits the wfc2d workspace test through the host fair queue; resubmits on exit 75.
out="$1"
cd "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d" || exit 1
for attempt in $(seq 1 30); do
  timeout 5400 repo scheduler run --class=test --lane=rustc --peak-mb=4096 --key=wfc-wfc2d-test -- repo cargo --store=shared --configuration=prototype --language=en -- test --locked --workspace > "$out" 2>&1
  rc=$?
  RUNLOG=$(ls -dt /Users/ueli/Documents/semio/.cache/f/runs/*/output.log 2>/dev/null | head -1)
  echo "attempt $attempt rc=$rc" >> "$out.status"
  if [ "$rc" != 75 ] && ! grep -q "lane pool" "$RUNLOG" "$out" 2>/dev/null; then echo done >> "$out.status"; exit $rc; fi
  sleep 120
done
