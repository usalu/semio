#!/bin/sh
# Heap-limit probes: the first-owner series probe at several JavaScriptCore RAM sizes (BUN_JSC_forceRAMSize, the child's heap target). Prints per-limit baseline, per-owner heap and the last value. Light (one process at a time, nice 10); run after run 17's plan completed.
cd /Users/ueli/Documents/semio || exit 1
BUN=/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/🗑️generated"
PROBE="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/🧪️tests/🪶️slice-memory/🔭️owners/🟨️.mjs"
for limit in 1024 2048 3072 4096; do
 echo "== forceRAMSize=$limit MB" >> "$G/heap-limit.log"
 PROBE_OWNERS=6 BUN_JSC_forceRAMSize=$((limit*1048576)) nice -n 10 "$BUN" "$PROBE" 0 40 >> "$G/heap-limit.log" 2>&1
done
cut -c1-300 "$G/heap-limit.log"
