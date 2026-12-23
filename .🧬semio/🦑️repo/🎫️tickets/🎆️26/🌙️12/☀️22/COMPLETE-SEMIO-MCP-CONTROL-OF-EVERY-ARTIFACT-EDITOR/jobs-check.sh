#!/bin/sh
# 💼️ One queue turn for the handed-back spawned jobs: brings them into the build copy, checks the touched crates, builds the
# gateway and the note model, runs the reactor laws and proves the history verbs live (🗑️generated/jobs/live.txt).
# Queue it as: NATIVE_FIRST=1 NATIVE_NEXT=2 NATIVE_MEMORY=2600 sh "$T/native-cargo.sh" --hold sh "$T/jobs-check.sh"
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; G="$PWD/$T/🗑️generated/jobs"; mkdir -p "$G"
B="$PWD/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun"
python3 "$T/sync-mcp.py" || exit 1
python3 "$T/runtime-guard/apply.py" copy || exit 1
export NATIVE_FIRST=1 NATIVE_MEMORY=2600
# a red check gives the copy back as it was, so that the set can be built without the job changes
K="$PWD/.cache/native-mcp/jobs-backup"; rm -rf "$K"; mkdir -p "$K"
python3 "$T/jobs-port.py" --check | sed -nE 's/^(ported|copied) //p' | sort -u > "$K/files"
python3 "$T/jobs-copy-backup.py" save "$K" || exit 1
python3 "$T/jobs-port.py" || { python3 "$T/jobs-copy-backup.py" restore "$K"; echo "error: port"; exit 1; }
sh "$T/native-cargo.sh" check --offline -p semio-plugin -p semio-plugin-reactor-turn -p semio-os-mcp || { python3 "$T/jobs-copy-backup.py" restore "$K"; echo "error: check red, copy restored without the job changes"; exit 1; }
: > "$T/jobs-landed"
rm -rf "$K"
echo CHECK-OK
sh "$T/live-gateway.sh" || { echo "error: gateway build"; exit 1; }
echo GATEWAY-OK
sh "$T/native-cargo.sh" --hold "$B" "$T/native-models.mjs" local --again note || { echo "error: note model"; exit 1; }
echo MODEL-OK
(cd .cache/native-mcp/src && "$B" test "./🧰️framework/🔨️modules/🎠️kernel/📥️events/🧪️tests/🟦️.ts" "./🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/🧵️spawned-jobs/🧪️tests/🟦️.ts")
"$B" "$T/jobs-live.mjs" "$G/ws" "$PWD/.cache/native-mcp/local-models/note/location.local-test.json" "$PWD/.cache/native-mcp/src/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated" "$PWD/.cache/native-mcp/gateway-built" 2>&1 | tee "$G/live.txt"
echo LIVE-DONE
# Freeze set 1 while this turn still holds the queue: a later turn may rebuild gateway-built.
sh "$T/take-set.sh" 1 || echo "error: take set 1"
# the laws run after the set is frozen: test-each gives the queue back once its binaries are built
SEMIO_MCP_COMPONENT_MODELS="$(cat "$PWD/.cache/native-mcp/local-models/note/location.local-test.json")" sh "$T/native-cargo.sh" test --offline -p semio-os-mcp --lib -- --ignored history_verbs_run_as_guest_jobs > "$G/component-law.log" 2>&1
echo "component law exit $?"
python3 "$T/test-each.py" jobs-reactor semio-plugin-reactor-turn
