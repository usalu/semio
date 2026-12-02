#!/bin/zsh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
G=$T/🗑️generated/H403; C=$T/wave-1127/coordination.md; O=$T/🧰️scripts/H425/off
n=$(grep -c " END " $G/train.log); off=$(cat $O 2>/dev/null || wc -l < $C)
for i in {1..10}; do (( $(grep -c " END " $G/train.log) > n )) && break; (( $(wc -l < $C) > off )) && break; sleep 10; done
echo "--- $(date +%H:%M) load $(uptime | sed 's/.*averages: //') images $(hdiutil info | grep -c image-path)"
tail -n +$((off+1)) $C | grep -v 'H425:' | cut -c1-600
wc -l < $C > $O
tail -4 $G/train.log; echo queue $(wc -l < $T/🧰️scripts/H403/queue.txt)
