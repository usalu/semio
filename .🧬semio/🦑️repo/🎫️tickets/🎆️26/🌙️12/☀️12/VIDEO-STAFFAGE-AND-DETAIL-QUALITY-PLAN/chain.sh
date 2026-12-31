#!/bin/zsh
cd /Users/niloufarghandehariyoon/Developer/semio
P=$(ls -d .*semio/*repo/*tickets/*26/*12/*12/VIDEO-STAFFAGE-AND-DETAIL-QUALITY-PLAN)
T=${TMPDIR:-/tmp}/semio-final; E=🎓️teaching/🏛️architecture/⚡️energy
pid=$1; video=$2; number=$3; old=$4; new=$5; shift 5
while kill -0 $pid 2>/dev/null; do sleep 10; done
clips=("$@"); half=$(( (${#clips} + 1) / 2 ))
"$P/pace.sh" "${(@)clips[1,$half]/#/$E/}" > $T/${video}_1.log 2>&1 &
[ ${#clips} -gt $half ] && { "$P/pace.sh" "${(@)clips[$((half+1)),-1]/#/$E/}" > $T/${video}_2.log 2>&1 & }
wait
grep -h -E "^exit|spoken" $T/${video}_[12].log | cut -c1-120
grep -q -h "exit 1" $T/${video}_[12].log && { echo "PACING FAILED"; exit 1; }
cat $T/${video}_[12].log $T/$old | grep spoken | awk '!s[$1]++' > $T/$new
cp $T/$new "$P/🗑️generated/"
"$P/final_check.sh" $video $number $new
