#!/bin/bash
# Retries the wfc2d workspace cargo run until the lane pool admits it. Usage: wfc2d-build-loop.sh <out> <cargo args...>
out="$1"; shift
cd "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d" || exit 1
for attempt in $(seq 1 60); do
  SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- "$@" > "$out" 2>&1
  if ! grep -q "lane pool cannot hold\|cannot open a lane" "$out"; then echo "done attempt $attempt" >> "$out.status"; exit 0; fi
  echo "attempt $attempt blocked" >> "$out.status"; sleep 90
done
