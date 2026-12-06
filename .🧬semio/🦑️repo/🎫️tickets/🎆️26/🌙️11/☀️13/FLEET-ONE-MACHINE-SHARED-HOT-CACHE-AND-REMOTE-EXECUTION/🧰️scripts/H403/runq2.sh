#!/bin/zsh
# queue runner with batching: like runq.sh, but starts ONE `repo land batch` for up to BATCH_MAX ready, file-disjoint queue lines (one gate cycle instead of one per stage; a red stage is named and left out, the rest lands). BATCH_MAX=1 restores single lands.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
L="$T/🗑️generated/H403"; D="$T/🧰️scripts/H403"; MAX=${BATCH_MAX:-6}
while [ -s $D/queue.txt ]; do
  until $D/slots.sh; do sleep 10; done
  picks=("${(@f)$(python3 -I $D/pick-batch.py $L/train.log $D/queue.txt $MAX $D/solo.txt)}")
  [ -z "$picks[1]" ] && { sleep 15; continue; }
  members=(); n=0
  for line in $picks; do
    p=(${=line}); i=$p[1]; st=$p[2]; a=$p[3]
    grep -v "^$i " $D/queue.txt > $D/queue.tmp; mv $D/queue.tmp $D/queue.txt
    if grep -q '"lane": "agent"' $st/stage.json; then c=/Users/ueli/semio-wave-sp/1201/H403/$i; rm -rf $c; cp -cR $st $c && sed -i '' 's|"lane": "agent"|"lane": "'$i'"|' $c/stage.json && st=$c; fi
    members+=("$i=$st:$a"); ((n++))
  done
  if (( n == 1 )); then s1=${members[1]#*=}; LAND_AFTER=${s1#*:} nohup $D/land1.sh $L ${members[1]%%=*} ${s1%%:*} >/dev/null 2>&1 &
  else nohup $D/land-batch.sh $L $D/queue.txt $D/solo.txt B$(date +%H%M%S) "${members[@]}" >/dev/null 2>&1 &
  fi
  sleep 20
done
