#!/usr/bin/env bash
# 🔂 After the 2D rerun ends, rerun 3D, viewer3d and viewer2d (their chain runs boot-hung on a clobbered shell module) and regenerate the report.
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"; M="$T/🗑️generated/matrix-v3"
until grep -q '^2d rerun rc=' "$M/all.log"; do sleep 30; done
for a in 3d viewer3d viewer2d; do echo "$a rerun start $(date +%H:%M)" >> "$M/all.log"; node "$T/matrix-v3/run.mjs" $a > "$M/all-$a.out" 2>&1; echo "$a rerun rc=$? $(date +%H:%M)" >> "$M/all.log"; done
node "$T/matrix-v3/report.mjs" > "$M/all-report.out" 2>&1; echo "report rc=$? $(date +%H:%M)" >> "$M/all.log"
