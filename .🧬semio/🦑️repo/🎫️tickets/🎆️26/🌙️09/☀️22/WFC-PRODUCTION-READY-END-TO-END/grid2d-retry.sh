#!/bin/bash
cd "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d" || exit 2
out="$1"; shift
for i in $(seq 1 25); do
  timeout 3000 repo cargo --store=isolated --configuration=prototype -- "$@" > "$out" 2>&1
  rc=$?
  if [ $rc -eq 0 ]; then echo "rc=0 attempt=$i" >> "$out"; exit 0; fi
  if grep -q "error" "$out" && ! grep -q "First failure (rustc) in semio-framework\|First failure (rustc) in semio-os\|semio-s-plugin-wfc-engine\|admission-tempfail\|capacity" "$out"; then echo "rc=$rc attempt=$i own-failure" >> "$out"; exit $rc; fi
  cp "$out" "$out.attempt$i"
  sleep 60
done
echo "rc=gave-up" >> "$out"
