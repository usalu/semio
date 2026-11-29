#!/bin/zsh
# usage (cwd = checkout): prove.sh <files-list> <out.jsonl> <budget> <attempts>: takes a slot, waits for the replica, runs on idle workers, releases the slot
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; W="$T/wave-1127"
slot=$(zsh "$T/🧰️scripts/H216/take-slot.sh" "$W")
echo "$slot" > "$2.slot"
sleep 35
zsh "$T/🧰️scripts/H202/run-proof.sh" "$1" "$2" "$3" "$4"
rm -r "$W/proof-slots/$slot"
echo released > "$2.slot"
