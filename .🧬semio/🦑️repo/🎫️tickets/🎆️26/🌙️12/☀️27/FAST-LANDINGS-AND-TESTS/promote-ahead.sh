#!/bin/zsh
# 🎓️ promote-ahead.sh <stage>: would-promote of a stage that changes tools, ahead of its turn in night-row.py, which takes the result for forty minutes when the sum is still the same.
T=${0:A:h}; python3 -I $T/land-dry.py $1 2>&1 | grep -A4 "^STOP" | sed "s/^/[asked ahead, the lift would stop here] /" | cut -c1-260; at=$(date +%s); sum=$(python3 -I $T/stage-sum.py $1 | cut -d' ' -f1); /bin/zsh $T/promote-row.sh $1; r=$?
print -r -- "{\"sum\":\"$sum\",\"at\":$at,\"exit\":$r}" > $T/🗑️generated/ahead-$1.json; exit $r
