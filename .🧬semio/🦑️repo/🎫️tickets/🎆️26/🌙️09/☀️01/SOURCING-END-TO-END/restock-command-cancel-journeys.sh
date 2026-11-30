#!/bin/sh
# 🌐 Sequential granted browser runs against 6081: surfaces, history transfer steps, operations probe (en).
cd /Users/ueli/Documents/semio || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END"; BUN="/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun"; O="$T/🗑️generated"
repo capacity run --memory=3072 --cpu=2 -- env JOURNEY=surfaces $BUN "$T/journey-surfaces.ts" en > "$O/restock-command-cancel-surfaces-en.log" 2>&1
repo capacity run --memory=3072 --cpu=2 -- env JOURNEY=history STEPS="import document" $BUN "$T/journey-history.ts" en > "$O/restock-command-cancel-history-en.log" 2>&1
repo capacity run --memory=3072 --cpu=2 -- env JOURNEY=probe-operations STEPS="cancel: a running" $BUN "$T/probe-operations-restock.ts" en > "$O/restock-command-cancel-ops-en.log" 2>&1
echo done > "$O/restock-command-cancel-journeys.done"
