#!/bin/bash
# Samples the live capacity status every 30 s for 10 minutes into 🗑️generated/live-check.
cd /Users/ueli/Documents/semio
D=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/REPO-RUST-CONTROL-PLANE-END-TO-END/🗑️generated/live-check"
for i in $(seq -w 1 20); do
  repo capacity status --json > "$D/s$i.json" 2>/dev/null
  sleep 30
done
echo done > "$D/done"
