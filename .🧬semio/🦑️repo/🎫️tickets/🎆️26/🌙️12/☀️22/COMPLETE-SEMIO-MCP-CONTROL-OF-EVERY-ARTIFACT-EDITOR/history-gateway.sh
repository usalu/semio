#!/bin/sh
# 🏎️ One queue turn that brings the spawned-job host into the build copy and builds the optimised gateway for live runs.
# Queue it as: NATIVE_FIRST=1 NATIVE_NEXT=1 NATIVE_MEMORY=2600 sh "$T/native-cargo.sh" --hold sh "$T/history-gateway.sh"
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"
python3 "$T/sync-mcp.py" || exit 1
python3 "$T/port-spawned-jobs.py" || exit 1
python3 "$T/runtime-guard/apply.py" copy || exit 1
python3 "$T/runtime-lifetime/apply.py" copy || exit 1
export NATIVE_FIRST=1 NATIVE_MEMORY=2600
exec sh "$T/live-gateway.sh"
