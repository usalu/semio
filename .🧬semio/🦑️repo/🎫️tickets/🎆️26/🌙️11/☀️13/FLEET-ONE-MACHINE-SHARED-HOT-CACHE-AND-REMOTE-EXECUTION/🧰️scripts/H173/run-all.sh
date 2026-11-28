#!/bin/zsh
# usage: run-all.sh <slot-dir>: offloads every proof test file (parallelism 2) and removes the slot when done
cd /Users/ueli/Documents/semio || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
G=$T/wave-1127/🗑️generated/H173
S=$T/🧰️scripts/H173
i=0
for f in $(cat $G/proof-files.txt); do i=$((i+1)); echo "$i $f"; done | xargs -P 2 -L 1 zsh -c 'zsh '"$S"'/retry-offload.sh "$1" '"$G"'/out-$0.json 4' 
rm -r "$1"
echo finished > $G/finished
