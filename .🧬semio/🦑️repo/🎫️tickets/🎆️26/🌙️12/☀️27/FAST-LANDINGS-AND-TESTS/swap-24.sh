#!/bin/zsh
echo "used once on 31 December, runs no more (kill rule of 31 December, 13:50)"; exit 4
# 🔀 swap-24.sh: lets the check of m10-wave-mend (repairs live) go before joint check 24: waits until 24 has laid its copy and recorded it, ends 24 there when it has no finished part, and queues the repair, 26 (24 with records-are-checked and the final set-gate steps, without the withdrawn stage) and 25 in this order (types-turn.py follows light-turns/order). Ends only the processes of 24 that fast-landings started.
T=${0:A:h}; G=$T/🗑️generated; l=$G/types7-joint-types-24-CHECK-ONLY-stage.log
until grep -aq '^copy: ' $l; do pgrep -f 'types-row.sh joint-types-24-CHECK' >/dev/null || { echo "24 ended by itself"; break; }; sleep 2; done
if grep -aq '^part ' $l; then echo "24 has finished a part already, it goes on"; else
 cp $l $l.swapped; for p in "$@"; do kill $p 2>/dev/null; done; sleep 3; pkill -f 'stage-types-7.sh joint-types-24-CHECK'; pkill -f 'stage-types-7.ts .*turn-8'; sleep 3; echo "24 ended with its copy laid $(date +%T)"
 python3 -I $T/light-keeper.py apart $G/types-joint-23.out /bin/zsh $T/types-joint-7.sh 26
fi
python3 -I $T/light-keeper.py apart $G/types-joint-21.out /bin/zsh $T/types-joint-7.sh 25
echo "queued $(date +%T)"
