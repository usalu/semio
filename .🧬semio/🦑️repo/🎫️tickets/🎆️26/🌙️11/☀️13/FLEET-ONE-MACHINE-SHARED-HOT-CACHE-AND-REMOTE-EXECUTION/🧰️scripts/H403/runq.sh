#!/bin/zsh
# queue runner: queue.txt lines "id stage [after-id]"; starts the first line whose after-id has landed and whose stage files do not overlap any running land (overlap.py). H412 typefix first once READY.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
L="$T/🗑️generated/H403"; D="$T/🧰️scripts/H403"
while [ -s $D/queue.txt ]; do
  until $D/slots.sh; do sleep 10; done
  id=""
  while read i s a; do
    ok=1; for d in ${(s:,:)a}; do grep -q "END $d rc=0" $L/train.log || ok=0; done
    if (( ok )); then
      python3 -I $D/overlap.py $L/train.log $s >/dev/null && { id=$i; st=$s; break; }
    fi
  done < $D/queue.txt
  [ -z "$id" ] && { sleep 15; continue; }
  grep -v "^$id " $D/queue.txt > $D/queue.tmp; mv $D/queue.tmp $D/queue.txt
  if grep -q '"lane": "agent"' $st/stage.json; then c=/Users/ueli/semio-wave-sp/1201/H403/$id; rm -rf $c; cp -cR $st $c && sed -i '' 's|"lane": "agent"|"lane": "'$id'"|' $c/stage.json && st=$c; fi
  nohup $D/land1.sh $L $id $st >/dev/null 2>&1 &
  sleep 20
done
