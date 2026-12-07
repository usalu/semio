#!/bin/zsh
setopt NO_BG_NICE
# queue runner with batching, crash-safe: like runq2.sh, but (1) every batch has a ledger of its members ($D/inflight/<id>.q) that is written before they leave queue.txt, (2) a batch is started by land-batch2.sh/land1b.sh, which restore the members at the queue head and write `END <id> rc=130` on cancel, kill or a failing batch-end, (3) the loop sweeps the ledgers of batches whose process is gone (a hard kill) before it picks, (4) queue.txt is only ever rewritten atomically (tmp + rename in one process). BATCH_MAX=1 restores single lands.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
L="$T/🗑️generated/H403"; D="$T/🧰️scripts/H403"; MAX=${BATCH_MAX:-6}
while [ -s $D/queue.txt ] || ls $D/inflight/*.q >/dev/null 2>&1; do
  python3 -I $D/qtool.py sweep $L/train.log $D/queue.txt $D/solo.txt $D/inflight >/dev/null 2>&1
  [ -s $D/queue.txt ] || { sleep 15; continue; }
  until $D/slots.sh; do sleep 10; done
  picks=("${(@f)$(python3 -I $D/pick-batch.py $L/train.log $D/queue.txt $MAX $D/solo.txt)}")
  [ -z "$picks[1]" ] && { sleep 15; continue; }
  members=(); ids=(); n=0; bid=B$(date +%H%M%S)
  for line in $picks; do
    p=(${=line}); i=$p[1]; st=$p[2]; a=$p[3]
    if /usr/bin/grep -q '"lane": "agent"' $st/stage.json; then c=/Users/ueli/semio-wave-sp/1201/H403/$i; rm -rf $c; cp -cR $st $c && sed -i '' 's|"lane": "agent"|"lane": "'$i'"|' $c/stage.json && st=$c; fi
    members+=("$i=$st:$a"); ids+=($i); ((n++))
  done
  (( n == 1 )) && bid=$ids[1]
  python3 -I $D/qtool.py pop $D/queue.txt $D/inflight/$bid.q $ids
  if (( n == 1 )); then s1=${members[1]#*=}; nohup $D/land1b.sh $L $D/queue.txt $D/solo.txt $ids[1] ${s1%%:*} "${s1#*:}" >/dev/null 2>&1 &
  else nohup $D/land-batch2.sh $L $D/queue.txt $D/solo.txt $bid "${members[@]}" >/dev/null 2>&1 &
  fi
  sleep 20
done
