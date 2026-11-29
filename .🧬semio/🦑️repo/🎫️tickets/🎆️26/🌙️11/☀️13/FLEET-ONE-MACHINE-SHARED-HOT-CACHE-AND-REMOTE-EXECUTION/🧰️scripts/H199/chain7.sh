#!/bin/zsh
# usage (cwd = checkout): chain7.sh <pid-to-wait-for> : after that process ends, the typecheck window and the overlay test run of the re-staged H92 alone (without stage-2), each repeated until a worker ran it
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; G="$T/wave-1127/🗑️generated/H199"
SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
while kill -0 "$1" 2>/dev/null; do sleep 20; done
tcstep(){ for r in $(seq 1 60); do rm -f "$1"; zsh "$T/🧰️scripts/H199/tc.sh" "$1" "$2"; [ -f "$1" ] && grep -q '"kind":"ran"' "$1" && return 0; sleep 90; done; return 1; }
teststep(){ for r in $(seq 1 60); do zsh "$T/🧰️scripts/H199/prove.sh" "$1" 5400 "$2"; python3 "$T/🧰️scripts/H199/complete.py" "$1" "$2" && return 0; sleep 90; done; return 1; }
tcstep "$G/tc-h92" "$SP/H199/stage-H92"
python3 "$T/🧰️scripts/H172/make-cum-proof.py" "$T/🧰️scripts/H199/proof92a" "$G/tests92.txt" "$SP/H199/stage-H92" > "$G/proof92a.files"
teststep "$G/p92a.jsonl" "$G/proof92a.files"
rm -rf "$T/🧰️scripts/H199/proof92a"
echo done > "$G/chain7.status"
