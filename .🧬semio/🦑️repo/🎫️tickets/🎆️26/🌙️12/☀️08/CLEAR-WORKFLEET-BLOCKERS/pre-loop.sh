#!/bin/zsh
cd /Users/ueli/Documents/semio
D="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS/🗑️generated/pre"
for n in 8 9 10 11 12 13; do
 sleep 600
 SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- check -p semio-framework-repo-cli -p semio-framework-replica-engine -p semio-framework-replica-tiers -p semio-framework-replica-daemon > "$D/loop$n.txt" 2>&1
 code=$?
 echo "iter $n $(date +%H:%M) exit $code" >> "$D/loop.log"
 if [ $code -ne 0 ]; then grep -a -E "^error" -A6 "$D/loop$n.txt" | head -20 | cut -c1-250 >> "$D/loop.log"; echo "FAILED" >> "$D/loop.log"; break; fi
done
echo DONE >> "$D/loop.log"
