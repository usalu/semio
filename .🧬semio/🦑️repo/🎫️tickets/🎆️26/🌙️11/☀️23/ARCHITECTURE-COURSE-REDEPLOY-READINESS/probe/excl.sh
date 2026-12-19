#!/bin/bash
. /private/tmp/claude-501/s/742790127951/scratchpad/env.sh
cd /Users/ueli/Documents/semio
for p in presence shortage away faults; do
  REHEARSAL_REUSE_BUILD=1 "$BUN" "$R/site-rehearsal.ts" "$E/r14/shared" --workers=1 --no-deps --project=$p > "$E/r14/x-$p.log" 2>&1
done
echo done > "$E/r14/x-done"
