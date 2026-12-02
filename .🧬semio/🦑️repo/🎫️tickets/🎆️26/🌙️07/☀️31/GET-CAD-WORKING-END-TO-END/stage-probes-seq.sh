#!/bin/sh
# 🔗️ Runs the construct and duplicate/delete probes one after another directly (light, no queue).
cd /Users/ueli/Documents/semio
JOURNEY=probe-construct "/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun" ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END/stage-probe-construct.ts" en de > ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END/🗑️generated/stage-probe-construct.log" 2>&1
JOURNEY=probe-dup "/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun" ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END/stage-probe-dup.ts" en > ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END/🗑️generated/stage-probe-dup.log" 2>&1
echo seq done >> ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END/🗑️generated/stage-probe-dup.log"
