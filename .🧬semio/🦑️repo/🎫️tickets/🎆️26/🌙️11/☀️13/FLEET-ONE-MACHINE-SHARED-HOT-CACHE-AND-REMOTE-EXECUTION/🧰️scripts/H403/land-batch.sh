#!/bin/zsh
# usage: land-batch.sh logdir queuefile solofile batchid id=stage:after ...   one `repo land batch` for stages whose files are disjoint
cd /Users/ueli/Documents/semio
LOG=$1; Q=$2; SOLO=$3; bid=$4; shift 4
D="${0:h}"
stages=(); for m in "$@"; do r=${m#*=}; stages+=(${r%%:*}); done
echo "$(date +%H:%M:%S) GATE-BEFORE $bid" >> $LOG/train.log
echo "$(date +%H:%M:%S) START $bid: repo land batch --rebase $stages --lang=en" >> $LOG/train.log
SEMIO_LAND_CACHE=$HOME/.l-H403 SEMIO_WORKSPACE_ROOT=/Users/ueli/Documents/semio SEMIO_LAND_LANE=H403 SEMIO_LAND_WAVE="Wave 1203 H403 batch" nice -n 10 repo land batch --rebase --json --lang=en $stages > $LOG/land-$bid.json 2> $LOG/land-$bid.txt
rc=$?
summary=$(python3 -I $D/batch-end.py $LOG/train.log $Q $SOLO $bid $rc $LOG/land-$bid.json "$@")
echo "$(date +%H:%M:%S) END $bid rc=$rc batch of ${#stages}: $summary" >> $LOG/train.log
echo "$(date +%H:%M:%S) GATE-AFTER $bid" >> $LOG/train.log
