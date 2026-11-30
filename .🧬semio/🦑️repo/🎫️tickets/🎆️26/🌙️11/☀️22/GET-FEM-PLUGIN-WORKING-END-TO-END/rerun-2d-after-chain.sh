#!/usr/bin/env bash
# 🔂 After the running chain writes its report, rerun the 2D editor matrix (the chain's 2D run was killed) and regenerate the report.
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"; M="$T/🗑️generated/matrix-v3"
n=$(grep -c '^report rc=' "$M/all.log"); until [ "$(grep -c '^report rc=' "$M/all.log")" -gt "$n" ]; do sleep 30; done
echo "2d rerun start $(date +%H:%M)" >> "$M/all.log"; node "$T/matrix-v3/run.mjs" 2d > "$M/all-2d.out" 2>&1; echo "2d rerun rc=$? $(date +%H:%M)" >> "$M/all.log"
node "$T/matrix-v3/report.mjs" > "$M/all-report.out" 2>&1; echo "report rc=$? $(date +%H:%M)" >> "$M/all.log"
