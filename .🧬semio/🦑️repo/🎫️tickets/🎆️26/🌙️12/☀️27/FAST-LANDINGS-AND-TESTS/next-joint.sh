#!/bin/zsh
# 🔁 next-joint.sh <old number> <new number> <judge name, first ones first>... -- <stage[=sum]>...: exchanges a joint type check that still WAITS for its place by a new one with other stages or sums. Refuses when the old one has begun. The files that must be judged (direct-list.py) go in front, in the order of the names. The place in light-turns/order passes on.
cd ${0:A:h}; G=🗑️generated; old=$1 new=$2; shift 2; names=(); while [ "$1" != -- ]; do names+=("$1"); shift; done; shift
grep -aq 'files$' $G/types7-joint-types-$old-CHECK-ONLY-stage.log && { echo "$old has begun, nothing exchanged"; exit 1; }
python3 -I joint-stage.py $new "$@" | tail -1; [ -d ~/.local/share/semio/joint-types-$new-CHECK-ONLY-stage ] || exit 2
python3 -I direct-list.py $names || exit 3; for n in $names; do cat $G/judge-$n.txt; done | awk '!s[$0]++' > first-joint-types-$new.txt; echo "$(wc -l < first-joint-types-$new.txt) files in front"
sed -i '' "s/^joint-types-$old /joint-types-$new /" ~/.local/share/semio/light-turns/order; sed -i '' "s/joint check $old/joint check $new/g" waiting-stages-2026-12-31.md orders/*-papers.md
python3 -I light-keeper.py apart "$PWD/$G/types-joint-$new.out" /bin/zsh "$PWD/types-joint-7.sh" $new
until ls ~/.local/share/semio/hub-slots/types7.lock.line | grep -q .; do sleep 1; done; sleep 2
for p in $(pgrep -f "types-joint-7.sh $old\$|types-row.sh joint-types-$old-|types-turn.py joint-types-$old-|stage-types-7.sh joint-types-$old-"); do ps -o pid=,lstart=,command= -p $p | cut -c1-200; done; echo "TO BE ENDED BY HAND: the old check $old (kill rule of 31 December, 13:50: this script only lists, whoever calls it looks at the list and ends exactly those numbers in a second command)"; sleep 1; ls ~/.local/share/semio/hub-slots/types7.lock.line
