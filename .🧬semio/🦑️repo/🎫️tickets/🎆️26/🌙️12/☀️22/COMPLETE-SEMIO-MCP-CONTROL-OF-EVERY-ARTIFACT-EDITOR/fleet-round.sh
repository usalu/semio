#!/bin/bash
# 🔁️ One round of live-next on two workers: bash fleet-round.sh <number>. Marks the tree while it is copied, then checks gateway and note component from the same copy; logs in 🗑️generated/fleet, results in .cache/f/remote-operations/day.
T="$(cd "$(dirname "$0")" && pwd)"; N="$1"; G="$T/🗑️generated/fleet"; cd "$T/../../../../../../.." || exit 1
python3 "$T/next-state.py" "in use: fleet session copies" "free"
head -1 "$T/report-live-tree.md" | grep -q 'fleet session copies' || { echo "live-next is not free"; exit 9; }
FLEET_WORKERS="g1-m02 g1-m07" python3 "$T/fleet-try.py" "$G/day-gateway-$N.log" 60 cargo carried --source=.cache/native-mcp/live-next --action=check --configuration=prototype --packages=semio-os-mcp --output=.cache/f/remote-operations/day/gateway-$N . &
gateway=$!
digest() { grep -m1 -aoE 'source: sent.*--source=[0-9a-f]{64}' "$G/day-gateway-$N.log" 2>/dev/null | grep -oE '[0-9a-f]{64}$'; }
until [ -n "$(digest)" ] || ! kill -0 $gateway 2>/dev/null; do sleep 2; done
D="$(digest)"; python3 "$T/next-state.py" "free: the fleet session has its copy" "fleet session copies"
[ -n "$D" ] || { echo "no copy was sent"; exit 1; }
echo "copy $D $(date +%T)"
FLEET_WORKERS="g1-m07 g1-m02" python3 "$T/fleet-try.py" "$G/day-note-$N.log" 60 cargo carried --source=$D --action=check --configuration=prototype --target=wasm32-wasip2 --packages=semio-hub-note-component --lib --output=.cache/f/remote-operations/day/note-$N 🌎️hub &
note=$!
wait $gateway; echo "gateway $? $(date +%T)"
wait $note; echo "note $? $(date +%T)"
