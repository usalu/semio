#!/bin/bash
. /private/tmp/claude-501/s/742790127951/scratchpad/env.sh
cd /Users/ueli/Documents/semio
run() { REHEARSAL_REUSE_BUILD=1 "$BUN" "$R/site-rehearsal.ts" "$E/r14/shared" "$@"; }
run --workers=3 --project=boot --project=desktop --project=phone --project=layout --project=pets > "$E/r14/f-shared.log" 2>&1
for p in presence shortage away faults reconnect chaos; do
  run --workers=1 --no-deps --project=$p > "$E/r14/f-$p.log" 2>&1
done
echo done > "$E/r14/final-done"
