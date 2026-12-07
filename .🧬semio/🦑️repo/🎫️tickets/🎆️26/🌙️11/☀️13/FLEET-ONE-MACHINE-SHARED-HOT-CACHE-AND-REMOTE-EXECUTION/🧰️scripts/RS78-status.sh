#!/bin/zsh
# usage: RS78-status.sh  -> prints status of my slice (queue positions 1-60 as of the snapshot slice.txt) under both orders
cd "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H403"
S=/Users/ueli/semio-wave-sp/1206/RS78
for o in "" after; do
 echo "## order=${o:-queue}"
 PRECHECK_ORDER=$o PRECHECK_TTL=0 python3 ../precheck/conflicts.py queue.txt 400 2>/dev/null | awk 'NR==FNR{s[$1]=1;next} ($1 in s) && $2!="OK"' $S/slice.txt - | cut -c1-330
done
