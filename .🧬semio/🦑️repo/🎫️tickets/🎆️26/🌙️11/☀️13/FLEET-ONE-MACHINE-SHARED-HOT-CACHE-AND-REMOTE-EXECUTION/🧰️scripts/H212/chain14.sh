#!/bin/zsh
# usage (cwd = checkout): chain14.sh : the cumulative land typecheck windows of H212 on idle workers (repeated until a worker ran each): H205+H92+stage-2, then stage-1 alone
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; G="$T/wave-1127/🗑️generated/H212"
SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
tcstep(){ for r in $(seq 1 40); do rm -f "$1"; zsh "$T/🧰️scripts/H212/tc.sh" "$1" "${@:2}"; [ -f "$1" ] && grep -q '"kind":"ran"' "$1" && return 0; sleep 60; done; return 1; }
tcstep "$G/tcA" "$SP/H205/stage" "$SP/H212/stage-H92" "$SP/H212/stage-2"
tcstep "$G/tc1" "$SP/H212/stage-1"
echo done > "$G/chain14.status"
