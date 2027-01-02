#!/bin/zsh
[ -n "$ZSH_VERSION" ] || exec /bin/zsh "$0" "$@"
# 🎖️ promote-row.sh <stage name>...: would-promote for one stage after the other, outside the slot, never two at a time on the machine (lock `would-promote.lock`; allowed by the main session, 30 December, 21:14). One line each: sum before and after, exit. Logs: 🗑️generated/promote-<stage>.log.
[ -n "$HUB_PLACE" ] || grep -qxF -- "$1" $HOME/.local/share/semio/hub-place-pass 2>/dev/null || { export HUB_PLACE=1; exec python3 -I ${0:A:h}/hub-place.py run fast-landings "would-promote of $1" 6 -- /bin/zsh ${0:A} "$@"; }  # 🎟️ one large thing at a time on the hub, 2 January 2027
T=${0:A:h}; G=$T/🗑️generated; cd /Users/ueli/Documents/semio || exit 9; worst=0
for n in "$@"; do
 a=$(python3 -I $T/stage-sum.py $n | head -1); /usr/bin/lockf -k $HOME/.local/share/semio/hub-slots/would-promote.lock nice -n 19 python3 -I $T/../FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/would-promote.py $n > $G/promote-$n.log 2>&1; p=$?; b=$(python3 -I $T/stage-sum.py $n | head -1)
 echo "== $n | ${a[1,16]} | exit $p | $(date +%T)$([ "$a" = "$b" ] || echo ' | THE STAGE CHANGED MEANWHILE')"; tail -3 $G/promote-$n.log | cut -c1-260; [ $p = 0 ] || worst=$p
done; exit $worst
