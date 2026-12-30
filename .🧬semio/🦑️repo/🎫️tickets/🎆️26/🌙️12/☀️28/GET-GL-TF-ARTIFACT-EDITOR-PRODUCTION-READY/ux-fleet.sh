#!/bin/sh
# usage: ux-fleet.sh <log name> <test-file|typecheck|cargo check> <path> : retries a fleet run until a worker takes it
T="$(cd "$(dirname "$0")" && pwd)"; L="$T/🗑️generated/ux/$1.log"; cd /Users/ueli/Documents/semio
i=0
while [ $i -lt 40 ]; do
  i=$((i+1))
  SEMIO_LANGUAGE=en repo fleet run $2 --on=any --platform=darwin-arm64 --seconds=3600 -- "$3" > "$L" 2>&1 && break
  grep -qE "no worker could take|Admission\(Ledger|was not read within|declined \(refused" "$L" && ! grep -qE "accepted by" "$L" || { grep -q "Admission(Ledger" "$L" || break; }
  sleep 90
done
echo "== $1 attempts=$i"
grep -E "^test result|panicked|^error(\[|:)|error TS| FAILED|^failures|finished on|no worker could|test-file:" "$L" | cut -c1-260 | head -40
