#!/bin/zsh
# pick.sh id stage ... : priority waiter; typefix of H412 goes first once its READY line exists
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
L="$T/🗑️generated/H403"; S="$T/🧰️scripts/H403/land1.sh"
until (( $(grep -c START $L/train.log) - $(grep -c END $L/train.log) < 2 )); do sleep 10; done
if grep -q "H412.*READY" $T/wave-1127/coordination.md && [ -d /Users/ueli/semio-wave-sp/1201/H412/typefix ] && ! grep -q "START H412" $L/train.log; then exec $S $L H412 /Users/ueli/semio-wave-sp/1201/H412/typefix; fi
exec $S $L $1 $2
