#!/bin/zsh
cd /Users/ueli/Documents/semio || exit 2
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS"
for n in c d e f; do
 ./$T/flight-retry.sh "$PWD/$T/🗑️generated/fly83/flight84$n"; rc=$?
 [ $rc -eq 0 ] && exit 0
 /usr/bin/grep -q "exit 75\|unstable" "$T/🗑️generated/fly83/flight84$n-r1.txt" || exit $rc
 echo "RETRY after $n rc=$rc $(date +%H:%M)" >> "$T/🗑️generated/fly83/flight84.loop"
done
