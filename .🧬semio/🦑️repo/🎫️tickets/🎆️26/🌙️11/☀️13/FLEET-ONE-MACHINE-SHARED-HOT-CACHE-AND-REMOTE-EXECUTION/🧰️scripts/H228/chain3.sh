#!/bin/zsh
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; G="$T/wave-1127/🗑️generated/H228"
while [ ! -f "$G/chain1.status" ]; do sleep 30; done
rm -f "$G/sweep-S1b.tsv"
zsh "$T/🧰️scripts/H228/sweep.sh" stage-1 "$G/tests-1b.txt" S1b
echo done > "$G/chain3.status"
