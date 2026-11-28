#!/bin/zsh
cd /Users/ueli/Documents/semio || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
G=$T/wave-1127/🗑️generated/H173
cat $G/rerun.txt | xargs -P 2 -L 1 zsh -c 'n=$(echo "$0" | sed "s#.*/p/\\(t[0-9]*\\)/.*#\\1#"); zsh '"$T"'/🧰️scripts/H173/retry-offload.sh "$0" '"$G"'/re-$n.json 12'
echo finished > $G/finished2
