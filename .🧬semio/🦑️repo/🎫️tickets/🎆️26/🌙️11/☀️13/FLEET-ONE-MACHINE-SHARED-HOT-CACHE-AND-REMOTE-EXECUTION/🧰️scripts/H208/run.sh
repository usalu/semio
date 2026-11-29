#!/bin/zsh
cd /Users/ueli/Documents/semio || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; G=$T/wave-1127/🗑️generated/H208; P=$T/wave-1127/proof-slots
slot=""
for i in $(seq 1 60); do for n in 1 2 3 4; do mkdir $P/slot-$n 2>/dev/null && { slot=$n; break; }; done; [ -n "$slot" ] && break; sleep 20; done
[ -z "$slot" ] && exit 1
printf 'H208\n%s\n' $(date +%s) > $P/slot-$slot/owner
for r in 1 2 3 4 5 6; do bun $T/🧰️scripts/H200/offload-proof.ts $G/out.jsonl 600 2 < $G/run.txt >> $G/run.log 2>&1; [ "$(grep -c '"kind":"ran"' $G/out.jsonl)" -ge 3 ] && break; sleep 30; done
rm -r $P/slot-$slot; echo finished >> $G/run.log
