#!/bin/zsh
export PATH="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/repo-door:$PATH"
setopt NO_BG_NICE
# usage: land-batch2.sh logdir queuefile solofile batchid id=stage:after ...   one `repo land batch` for stages whose files are disjoint, crash-safe: the members are in $D/inflight/<batchid>.q (the runner wrote it before it took them out of the queue); a cancel, a kill of this script or a failing batch-end restores them at the queue head and writes `END <batchid> rc=130`, a batch that was killed hard is restored by the next sweep of the runner.
cd /Users/ueli/Documents/semio
LOG=$1; Q=$2; SOLO=$3; bid=$4; shift 4
D="${0:h}"; IN=$D/inflight; mkdir -p $IN; echo $$ > $IN/$bid.pid
[[ -f $IN/$bid.q ]] || { for m in "$@"; do r=${m#*=}; print -r -- "${m%%=*} ${r%%:*} ${r#*:}"; done > $IN/$bid.q }
child=""; ended=""
finish() {
  [[ -z $ended ]] && python3 -I $D/qtool.py restore $LOG/train.log $Q $SOLO $IN $bid >/dev/null 2>&1
  rm -f $IN/$bid.q $IN/$bid.pid
}
interrupt() { [[ -n $child ]] && kill -TERM $child 2>/dev/null; finish; ended=1; exit 130 }
trap interrupt INT TERM HUP
trap finish EXIT
stages=(); for m in "$@"; do r=${m#*=}; stages+=(${r%%:*}); done
echo "$(date +%H:%M:%S) GATE-BEFORE $bid" >> $LOG/train.log
echo "$(date +%H:%M:%S) START $bid: repo land batch --rebase $stages --lang=en" >> $LOG/train.log
SEMIO_LAND_RESULT=$LOG/land-$bid.json SEMIO_LAND_CACHE=$HOME/.l-H403 SEMIO_WORKSPACE_ROOT=/Users/ueli/Documents/semio SEMIO_LAND_LANE=H403 SEMIO_LAND_WAVE="Wave 1206 H403 batch" repo capacity run --memory=1024 --lang=en -- repo land batch --rebase --json --lang=en $stages > $LOG/land-$bid.out 2> $LOG/land-$bid.txt &
child=$!
wait $child
rc=$?
child=""
[ -s $LOG/land-$bid.json ] || cp $LOG/land-$bid.out $LOG/land-$bid.json
summary=$(python3 -I $D/batch-end.py $LOG/train.log $Q $SOLO $bid $rc $LOG/land-$bid.json "$@") || exit 1
echo "$(date +%H:%M:%S) END $bid rc=$rc batch of ${#stages}: $summary" >> $LOG/train.log
ended=1
echo "$(date +%H:%M:%S) GATE-AFTER $bid" >> $LOG/train.log
rm -f $IN/$bid.q $IN/$bid.pid
