#!/bin/zsh
# usage (cwd = checkout): chain10.sh <pid-to-wait-for> : after that process ends, the final typecheck window of H191/stage-1 (repeated until a worker ran it)
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; G="$T/wave-1127/🗑️generated/H199"
SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
for r in $(seq 1 80); do rm -f "$G/tc-stage1d"; zsh "$T/🧰️scripts/H199/tc.sh" "$G/tc-stage1d" "$SP/H191/stage-1"; [ -f "$G/tc-stage1d" ] && grep -q '"kind":"ran"' "$G/tc-stage1d" && break; sleep 60; done
echo done > "$G/chain10.status"
