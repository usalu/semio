#!/bin/zsh
# usage (cwd = checkout): watch.sh [max-seconds] : waits for a change of a train log or its land files (default 14 min), prints a compact status
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/wave-1127";S=$T/🗑️generated/H328/watch.size
mkdir -p $T/🗑️generated/H328
sig(){ stat -f %z $T/🗑️generated/H327/train.log $T/🗑️generated/H329/train.log 2>/dev/null | tr '\n' ' '; ls $T/🗑️generated/H327 | tr '\n' ' '; }
old=$(cat $S 2>/dev/null);n=0;max=$(( ${1:-840} / 3 ))
until [ "$(sig)" != "$old" ] || [ $n -ge $max ]; do sleep 3; n=$((n+1)); done
sleep 20; sig > $S
date +%H:%M
tail -1 $T/🗑️generated/H327/train.log | cut -c1-230
tail -1 $T/🗑️generated/H329/train.log 2>/dev/null | cut -c1-120
ls -t $T/🗑️generated/H327 | head -2 | tr '\n' ' '
grep -E "RED|FAIL|stale|H328|rebase" $T/coordination.md | tail -1 | cut -c1-260
