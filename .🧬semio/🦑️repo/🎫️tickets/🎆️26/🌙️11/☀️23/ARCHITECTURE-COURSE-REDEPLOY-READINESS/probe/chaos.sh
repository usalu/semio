#!/bin/bash
. /private/tmp/claude-501/s/742790127951/scratchpad/env.sh
cd /Users/ueli/Documents/semio
REHEARSAL_REUSE_BUILD=1 "$BUN" "$R/site-rehearsal.ts" "$E/r14/shared" --workers=1 --no-deps --project=chaos > "$E/r14/x-chaos.log" 2>&1
REHEARSAL_REUSE_BUILD=1 "$BUN" "$R/site-rehearsal.ts" "$E/r14/shared" --workers=1 --no-deps --project=reconnect > "$E/r14/x-reconnect.log" 2>&1
echo done > "$E/r14/chaos-done"
