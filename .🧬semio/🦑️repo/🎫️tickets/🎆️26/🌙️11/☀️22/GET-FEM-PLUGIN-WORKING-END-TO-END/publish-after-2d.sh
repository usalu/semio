#!/usr/bin/env bash
# 🚀 Wait for the running 2D rerun to end, then publish the already-built wasm and run the full chain on it.
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"; M="$T/🗑️generated/matrix-v3"
while tasklist //FI "PID eq 28792" 2>/dev/null | grep -q node; do sleep 30; done; echo "2d rerun end $(date +%H:%M)" >> "$M/all.log"
cp -r "$M" "$T/🗑️generated/matrix-v3-1946" && rm -rf "$M/2d" "$M/3d" "$M/viewer2d" "$M/viewer3d"
bash "$T/publish-and-chain.sh" --publish "wasm src 21:20"
