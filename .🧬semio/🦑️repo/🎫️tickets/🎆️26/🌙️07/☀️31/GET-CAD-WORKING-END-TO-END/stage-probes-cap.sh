#!/bin/sh
# 🔗️ Runs the construct then duplicate/delete probes (en, de) each under its own capacity grant.
cd /Users/ueli/Documents/semio
for p in construct dup; do
  JOURNEY=probe-$p /Users/ueli/.local/bin/repo capacity run --lang=en --memory=2048 --cpu=2 -- "/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun" ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END/stage-probe-$p.ts" en de > ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END/🗑️generated/stage-probe-$p.log" 2>&1
  cp ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END/🗑️generated/journey/cad-journey-probe-$p.json" /dev/null 2>/dev/null
done
echo seq done >> ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END/🗑️generated/stage-probe-dup.log"
