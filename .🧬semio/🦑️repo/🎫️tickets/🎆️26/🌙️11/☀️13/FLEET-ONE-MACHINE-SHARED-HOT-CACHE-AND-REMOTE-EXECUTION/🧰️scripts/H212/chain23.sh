#!/bin/zsh
# usage (cwd = checkout): chain23.sh : the final proofs of the restaged stages (07:45 state): cumulative land typecheck of H205+H92+stage-2, then every touched test file of the chain on cum-B (H205+H92) and cum-A (H205+H92+stage-2), one file per call
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; G="$T/wave-1127/🗑️generated/H212"
SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
for r in $(seq 1 40); do rm -f "$G/tcE"; zsh "$T/🧰️scripts/H212/tc.sh" "$G/tcE" "$SP/H205/stage" "$SP/H212/stage-H92" "$SP/H212/stage-2"; [ -f "$G/tcE" ] && grep -q '"kind":"ran"' "$G/tcE" && break; sleep 60; done
rm -f "$G/sweep-A2.tsv" "$G/sweep-B2.tsv"
zsh "$T/🧰️scripts/H212/sweep.sh" cum-B "$G/tests-92.txt" B2 &
zsh "$T/🧰️scripts/H212/sweep.sh" cum-A "$G/tests-92.txt" A2
wait
echo done > "$G/chain23.status"
