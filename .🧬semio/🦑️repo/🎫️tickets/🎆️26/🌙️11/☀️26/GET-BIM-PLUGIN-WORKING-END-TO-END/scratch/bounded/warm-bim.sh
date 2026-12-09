#!/bin/sh
# Warm bim measurement: run only after run 17's graph plan completed and the host is idle. No timeout wrapper: repo reports progress and supports cancellation; watch for 20 min without a progress line.
cd /Users/ueli/Documents/semio || exit 1
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/🗑️generated"
OUT="$G/warm-bim.log"
: > "$OUT"
for pass in cold warm; do
 echo "== $pass $(date +%s)" >> "$OUT"
 SEMIO_MACHINE_STATE_DIRECTORY=$PWD/.cache /usr/bin/time -l repo run @semio-tech/framework-os-dev:activate-bim-react-prototype --dry-run >> "$OUT" 2>&1
 echo "== $pass exit $? $(date +%s)" >> "$OUT"
done
grep -E "^== |maximum resident|peak memory footprint|real|\[slice-release\]|\[owner-checkpoint\]|plan" "$OUT" | cut -c1-240
