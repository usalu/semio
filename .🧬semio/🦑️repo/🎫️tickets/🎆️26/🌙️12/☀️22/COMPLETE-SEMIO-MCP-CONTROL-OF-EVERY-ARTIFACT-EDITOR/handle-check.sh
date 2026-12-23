#!/bin/sh
# 🎫️ One queue turn for the MCP job handle of long calls, after set 1 is built (jobs-landed): applies job-handle.py to the
# build copy, checks and tests it there, and applies it to the live tree only when green; a red turn gives the copy back.
# Queue it as: NATIVE_FIRST=1 NATIVE_NEXT=3 NATIVE_MEMORY=2600 sh "$T/native-cargo.sh" --hold sh "$T/handle-check.sh"
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; C=".cache/native-mcp/src"
U="🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🖥️ui/🧪️tests"
[ -f "$T/jobs-landed" ] || { echo "error: the spawned jobs are not in the copy yet"; exit 1; }
python3 "$T/sync-mcp.py" || exit 1
mkdir -p "$C/$U/🧫️fixtures/⏳️deferred-call"
cp "$U/🧫️fixtures/⏳️deferred-call/🔣️.json" "$C/$U/🧫️fixtures/⏳️deferred-call/"
cp "$U/⏳️deferred-call.test.ts" "$C/$U/"
python3 "$T/job-handle.py" "$C" || { python3 "$T/job-handle.py" --revert "$C"; echo "error: apply"; exit 1; }
export NATIVE_FIRST=1 NATIVE_MEMORY=2600
sh "$T/native-cargo.sh" check --offline -p semio-os-mcp || { python3 "$T/job-handle.py" --revert "$C"; echo "error: check red, copy restored"; exit 1; }
echo CHECK-OK
python3 "$T/test-each.py" jobs-handle semio-os-mcp-tools-gateway
grep -q "a_call_that_outlives_its_wait.* ok$" "$T/🗑️generated/shared/jobs-handle.log" || { echo "error: the deferred-call law is red; live tree unchanged"; exit 1; }
python3 "$T/job-handle.py" && echo LIVE-APPLIED
