#!/bin/zsh
[ -n "$ZSH_VERSION" ] || exec /bin/zsh "$0" "$@"
# ⚖️ types-row.sh <stage name>...: the light type check (since 30 December, 22:48 the ordinary way for types) for one stage after the other, one line each: sum, exit, the three zeros. Logs: 🗑️generated/types7-<stage>.log.
T=${0:A:h}; G=$T/🗑️generated; cd /Users/ueli/Documents/semio || exit 9; worst=0
for n in "$@"; do
 sum=$(python3 -I $T/stage-sum.py $n 2>&1 | head -1); TYPES7_MEMORY=${TYPES7_MEMORY:-3072} TYPES7_HEAP=${TYPES7_HEAP:-2300} nice -n 19 zsh $T/../FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/stage-types-7.sh $n ${PER:-48} > $G/types7-$n.log 2>&1; r=$?; after=$(python3 -I $T/stage-sum.py $n 2>&1 | head -1)
 echo "== $n | ${sum[1,16]} | exit $r | $(date +%T)$([ "$sum" = "$after" ] || echo ' | THE STAGE CHANGED MEANWHILE')"; grep -aE 'files$|^NEW|LOADED|VERDICT|ENDED|ITSELF|bounded\] exit' $G/types7-$n.log | cut -c1-330 | tail -${LINES_EACH:-16}
 grep -qa '^LOADED .* 0 of them live.s .* 0 seen twice, .* 0 not found' $G/types7-$n.log || { echo "NO VERDICT: $(grep -a 'changes no TypeScript' $G/types7-$n.log || echo 'the three zeros are missing')"; [ $r = 0 ] && r=3; }; [ $r = 0 ] || worst=$r
done; exit $worst
