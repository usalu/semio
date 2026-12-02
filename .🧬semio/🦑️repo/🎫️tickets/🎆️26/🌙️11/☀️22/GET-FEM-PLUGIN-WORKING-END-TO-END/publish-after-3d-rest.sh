#!/usr/bin/env bash
# ⏭️ Wait for the multi-pass 3D rerun to finish, then publish the built wasm and run the full chain. Usage: publish-after-3d-rest.sh <label>
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"
while ps -ef | grep -v grep | grep -q rerun-3d-rest.sh; do sleep 30; done
cp -r "$T/🗑️generated/matrix-v3" "$T/🗑️generated/matrix-v3-pre-$(date +%H%M)"
bash "$T/publish-and-chain.sh" --publish "$1"
