#!/bin/zsh
# ⛓️ types-chain.sh, takes the first line of types-queue.txt again and again until it is empty, so the order can be changed at any time by editing that file (TYPES7_IMPORTERS=no: only the changed files, about 2 minutes each; the importers then belong in a joint check): types-small.sh for each stage, one after the other, urgent ones first; none starts below 28,672 MiB of free disk. One verdict line per stage at the end of its own log.
T=${0:A:h}; export TYPES7_MEMORY=${TYPES7_MEMORY:-3072} TYPES7_HEAP=${TYPES7_HEAP:-2300}
while s=$(grep -v "^#" $T/types-queue.txt | grep -m1 .); [ -n "$s" ]; do grep -vxF -- "$s" $T/types-queue.txt > $T/types-queue.txt.n; mv $T/types-queue.txt.n $T/types-queue.txt
 f=$(df -k /System/Volumes/Data | tail -1 | awk '{print int($4/1024)}'); [ "$f" -ge 28672 ] || { echo "$(date +%T) $s NOT STARTED: $f MiB free"; exit 3; }
 sum=$(python3 -I $T/stage-sum.py $s | cut -c1-16); /bin/zsh $T/types-small.sh $s > /dev/null 2>&1; r=$?; l=$T/🗑️generated/types7-${s%-stage}-stage.log; now=$(python3 -I $T/stage-sum.py $s | cut -c1-16); [ "$sum" = "$now" ] || echo "$(date +%T) $s THE STAGE CHANGED while it was judged, repeat it"; echo "$(date +%T) $s $sum exit $r | $(grep -a '^VERDICT' $l | tail -1 | cut -c1-160)"; [ $r = 0 ] || python3 -I $T/known-on-live.py $s | cut -c1-300 | sed "s/^JUDGED/$(date +%T) $s VERDICT AFTER COMPARISON/"
done
