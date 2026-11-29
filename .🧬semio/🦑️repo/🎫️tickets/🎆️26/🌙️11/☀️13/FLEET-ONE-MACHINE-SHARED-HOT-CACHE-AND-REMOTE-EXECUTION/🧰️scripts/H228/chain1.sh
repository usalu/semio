#!/bin/zsh
# usage (cwd = checkout): chain1.sh : the touched test files of SP/H228/stage-1 on its real layout (one file per call), then its land typecheck window
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; G="$T/wave-1127/🗑️generated/H228"
SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
rm -f "$G/sweep-S1.tsv"
zsh "$T/🧰️scripts/H228/sweep.sh" stage-1 "$G/tests-1.txt" S1
for r in $(seq 1 20); do rm -f "$G/tcS1"; zsh "$T/🧰️scripts/H228/tc.sh" "$G/tcS1" "$SP/H228/stage-1"; [ -f "$G/tcS1" ] && grep -q '"kind":"ran"' "$G/tcS1" && break; sleep 60; done
echo done > "$G/chain1.status"
