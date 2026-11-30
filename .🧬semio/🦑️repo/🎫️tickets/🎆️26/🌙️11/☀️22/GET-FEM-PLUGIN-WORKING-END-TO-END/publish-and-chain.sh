#!/usr/bin/env bash
# 🔗 Publish the built FEM wasm (optional) and run the full browser matrix chain 2d → 3d → viewer3d → viewer2d → report. Usage: publish-and-chain.sh [--build|--publish] [label]
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"; M="$T/🗑️generated/matrix-v3"; mkdir -p "$M"
if [ "$1" = "--build" ]; then bash "$T/fem-wasm-pipeline.sh" 40; tail -1 "$T/🗑️generated/pipe/attempts.log" | grep -q published || { echo "build/publish failed $(date +%H:%M)" >> "$M/all.log"; exit 1; }; shift; elif [ "$1" = "--publish" ]; then bash "$T/fem-wasm-pipeline.sh" 1 --publish-only; tail -1 "$T/🗑️generated/pipe/attempts.log" | grep -q published || { echo "publish failed $(date +%H:%M)" >> "$M/all.log"; exit 1; }; shift; fi
echo "chain start $(date +%H:%M) ($1)" >> "$M/all.log"
for a in 2d 3d viewer3d viewer2d; do
  for k in 1 2; do curl -s -o /dev/null --max-time 300 http://127.0.0.1:6086/; curl -s -o /dev/null --max-time 300 http://127.0.0.1:6087/; done
  echo "$a start $(date +%H:%M)" >> "$M/all.log"; node "$T/matrix-v3/run.mjs" $a > "$M/all-$a.out" 2>&1; echo "$a rc=$? $(date +%H:%M)" >> "$M/all.log"
done
node "$T/matrix-v3/report.mjs" > "$M/all-report.out" 2>&1; echo "report rc=$? $(date +%H:%M)" >> "$M/all.log"
