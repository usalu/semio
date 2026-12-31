#!/bin/zsh
echo "used once on 31 December, runs no more (kill rule of 31 December, 13:50)"; exit 4
# ✂️ end-27-after-11.sh: ends joint check 27 between two parts, after part 11, so that its 3 GB serve the critical path (coordinating session, 06:16). Finished parts stay in its log and count (judged.py).
l=${0:A:h}/🗑️generated/types7-joint-types-27-CHECK-ONLY-stage.log
until grep -aq '^read in part 11' $l; do pgrep -f 'types-row.sh joint-types-27-CHECK' >/dev/null || exit 0; sleep 1; done
cp $l $l.kept; pkill -f 'types-row.sh joint-types-27-CHECK'; pkill -f 'types-turn.py joint-types-27-CHECK'; pkill -f 'stage-types-7.sh joint-types-27-CHECK'; pkill -f 'bounded.py .*stage-types-7.ts .*turn-8'; echo "27 ended after part 11 $(date +%T)"
