#!/bin/zsh
export PATH="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/repo-door:$PATH"
setopt NO_BG_NICE
# usage: land1b.sh logdir queuefile solofile id stage after   one `repo land` of a single stage, crash-safe like land-batch2.sh (ledger $D/inflight/<id>.q, END rc=130 and a requeue at the queue head on cancel).
cd /Users/ueli/Documents/semio
LOG=$1; Q=$2; SOLO=$3; id=$4; stage=$5; after=$6
D="${0:h}"; IN=$D/inflight; mkdir -p $IN; echo $$ > $IN/$id.pid
[[ -f $IN/$id.q ]] || print -r -- "$id $stage $after" > $IN/$id.q
child=""; ended=""
finish() {
  [[ -z $ended ]] && python3 -I $D/qtool.py restore $LOG/train.log $Q $SOLO $IN $id >/dev/null 2>&1
  rm -f $IN/$id.q $IN/$id.pid
}
interrupt() { [[ -n $child ]] && kill -TERM $child 2>/dev/null; finish; ended=1; exit 130 }
trap interrupt INT TERM HUP
trap finish EXIT
echo "$(date +%H:%M:%S) GATE-BEFORE $id" >> $LOG/train.log
echo "$(date +%H:%M:%S) START $id: repo land --rebase $stage --lang=en" >> $LOG/train.log
SEMIO_LAND_CACHE=$HOME/.l-H403 SEMIO_WORKSPACE_ROOT=/Users/ueli/Documents/semio SEMIO_LAND_LANE=H403 SEMIO_LAND_WAVE="Wave 1206 H403" repo capacity run --memory=1024 --lang=en -- repo land --rebase "$stage" --lang=en > $LOG/land-$id.txt 2>&1 &
child=$!
wait $child
rc=$?
child=""
echo "$(date +%H:%M:%S) END $id rc=$rc $(/usr/bin/grep -E 'Landed|Refused|rollback' $LOG/land-$id.txt | tail -2 | cut -c1-250)" >> $LOG/train.log
if (( rc == 3 )); then
  n=$(( $(/usr/bin/grep -c "^[^ ]* REQUEUE $id infra " $LOG/train.log) + 1 ))
  if (( n <= ${INFRA_RETRIES:-6} )); then
    python3 -I - $Q "$id $stage $after" <<'P'
import os,sys
q,line=sys.argv[1:3];t=q+".tmp%d"%os.getpid();open(t,"w").write(open(q).read()+line.rstrip()+"\n");os.replace(t,q)
P
    echo "$(date +%H:%M:%S) REQUEUE $id infra $n/${INFRA_RETRIES:-6} rc=3: every gate that did not pass was unverified (infrastructure), nothing was judged against the stage, requeued as it is without a restage" >> $LOG/train.log
  else echo "$(date +%H:%M:%S) DONE $id rc=1 Refused (infrastructure) unverified in ${INFRA_RETRIES:-6} tries; the stage is not at fault: requeue it as it is, no restage" >> $LOG/train.log; fi
fi
ended=1
echo "$(date +%H:%M:%S) GATE-AFTER $id" >> $LOG/train.log
rm -f $IN/$id.q $IN/$id.pid
