#!/bin/zsh
# usage (cwd = checkout): chain6.sh : the typecheck window of H191/stage-1 once more after the fix of the route types (repeated until a worker ran it)
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; G="$T/wave-1127/🗑️generated/H199"
SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
tcstep(){ for r in $(seq 1 60); do rm -f "$1"; zsh "$T/🧰️scripts/H199/tc.sh" "$1" "$2"; [ -f "$1" ] && grep -q '"kind":"ran"' "$1" && return 0; sleep 90; done; return 1; }
tcstep "$G/tc-stage1b" "$SP/H191/stage-1"
echo done > "$G/chain6.status"
