#!/bin/zsh
# 🚦 give-way.sh <number in the lane> <stage checked beside it>: a joint check in the lane gives way to a more urgent small one at the memory gate: once its copy is laid and recorded, and only while no part of it is finished and the small one has not ended, it is ended and queued again after the small one. A running part is never cut.
T=${0:A:h}; G=$T/🗑️generated; n=$1; l=$G/types7-joint-types-$n-CHECK-ONLY-stage.log; small=$2
until grep -aq '^copy: ' $l; do pgrep -f "types-row.sh joint-types-$n-CHECK" >/dev/null || exit 0; sleep 2; done; sleep 3
pgrep -f "types-small.sh $small" >/dev/null || { echo "$small has ended, $n goes on"; exit 0; }
grep -aqE '^part |admitted command: 1 job\(s\), 3072' $l && { echo "$n computes already, it goes on"; exit 0; }
for x in "types-joint-7.sh $n" "types-row.sh joint-types-$n-" "types-turn.py joint-types-$n-" "stage-types-7.sh joint-types-$n-" "bounded.py .*stage-types-7.ts .*turn-8"; do pgrep -fl "$x"; done; echo "TO BE ENDED BY HAND, then: light-keeper.py apart … types-joint-7.sh $n (kill rule of 31 December, 13:50: this script only lists, whoever calls it looks at the list and ends exactly those numbers in a second command)"; exit 4
while pgrep -f "types-small.sh $small" >/dev/null; do sleep 5; done
python3 -I $T/light-keeper.py apart $G/types-joint-$n.out /bin/zsh $T/types-joint-7.sh $n; echo "$n queued again $(date +%T)"
