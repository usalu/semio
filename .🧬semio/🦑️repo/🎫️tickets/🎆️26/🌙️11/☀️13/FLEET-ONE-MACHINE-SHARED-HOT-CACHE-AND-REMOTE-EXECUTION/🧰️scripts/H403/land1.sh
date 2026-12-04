#!/bin/zsh
# usage: land1.sh logdir id stage...   (batch if >1 stage)
cd /Users/ueli/Documents/semio
LOG=$1; id=$2; shift 2
SP=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad
echo "$(date +%H:%M:%S) GATE-BEFORE $id $(echo)" >> $LOG/train.log
if (( $# > 1 )); then cmd=(repo land batch --rebase "$@" --lang=en); else cmd=(repo land --rebase "$1" --lang=en); fi
echo "$(date +%H:%M:%S) START $id: $cmd" >> $LOG/train.log
SEMIO_LAND_CACHE=$HOME/.l-H403 SEMIO_WORKSPACE_ROOT=/Users/ueli/Documents/semio SEMIO_LAND_LANE=H403 SEMIO_LAND_WAVE="Wave 1201 H403" nice -n 10 $cmd > $LOG/land-$id.txt 2>&1
rc=$?
echo "$(date +%H:%M:%S) END $id rc=$rc $(grep -E 'Landed|Refused|rollback' $LOG/land-$id.txt | tail -2 | cut -c1-250)" >> $LOG/train.log
if (( rc == 3 )); then echo "$id $1 U1c" >> "${0:h}/queue.txt"; echo "$(date +%H:%M:%S) REQUEUE $id rc=3 capacity" >> $LOG/train.log; fi
echo "$(date +%H:%M:%S) GATE-AFTER $id $(echo)" >> $LOG/train.log
