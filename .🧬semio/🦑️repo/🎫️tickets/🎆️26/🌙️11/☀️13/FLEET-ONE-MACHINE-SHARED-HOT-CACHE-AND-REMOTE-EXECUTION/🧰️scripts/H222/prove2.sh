#!/bin/zsh
# usage (cwd = checkout): prove2.sh <files-list> <out.jsonl> <budget-seconds>: takes a slot, waits for the replica, runs EVERY listed file on idle workers (retrying while none is idle), releases the slot
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; W="$T/wave-1127"
slot=$(zsh "$T/🧰️scripts/H222/take-slot.sh" "$W")
echo "$slot" > "$2.slot"
sleep 35
ATTEMPTS=12 PAR=1 zsh "$T/🧰️scripts/H172/run-proof.sh" "$2" "$3" "$1"
rm -r "$W/proof-slots/$slot"
echo released > "$2.slot"
