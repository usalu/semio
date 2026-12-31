#!/bin/zsh
[ -n "$ZSH_VERSION" ] || exec /bin/zsh "$0" "$@"
# ⛓️ types-then-promote.sh <stage name>...: for each stage the light type check against live, then, only when it is clean and the stage unchanged, would-promote outside the slot (allowed by the main session, 30 December, 21:14: one at a time, nice 19). Logs: 🗑️generated/types7-<stage>.log and promote-<stage>.log.
T=${0:A:h}; G=$T/🗑️generated; F=$T/../FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS; cd /Users/ueli/Documents/semio || exit 9; worst=0
for n in "$@"; do
 sum=$(python3 -I $T/stage-sum.py $n) || exit 9; echo "== $n ${sum[1,12]} $(date +%T)"
 TYPES7_MEMORY=4096 TYPES7_HEAP=2600 nice -n 19 zsh $F/stage-types-7.sh $n 32 > $G/types7-$n.log 2>&1; r=$?; echo "types exit $r $(date +%T)"; grep -aE '^part|^NEW|LOADED|VERDICT|FAILED|ENDED' $G/types7-$n.log | cut -c1-260 | tail -12
 [ $r = 0 ] || { worst=$r; continue; }
 [ "$sum" = "$(python3 -I $T/stage-sum.py $n)" ] || { echo "the stage changed meanwhile"; worst=4; continue; }
 /usr/bin/lockf -k $HOME/.local/share/semio/hub-slots/would-promote.lock nice -n 19 python3 -I $F/would-promote.py $n > $G/promote-$n.log 2>&1; p=$?; echo "would-promote exit $p $(date +%T)"; tail -4 $G/promote-$n.log | cut -c1-260; [ $p = 0 ] || worst=$p
done; exit $worst
