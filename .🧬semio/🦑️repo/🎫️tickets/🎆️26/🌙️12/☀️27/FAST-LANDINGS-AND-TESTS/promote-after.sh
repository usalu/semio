#!/bin/zsh
# 🎟️ promote-after.sh <id of a light run, or -> <stage>...: waits for the end of that run, then one promote-together.sh for the stages in landing order; starts from 23,552 MiB of free disk on, tells the free disk before, at the lowest and 60 s after (exception of the coordinating session, 31 December, 14:00 and 14:10). It does not end a call that falls below 23,040 by itself: it says so, and the caller decides.
T=${0:A:h}; id=$1; shift; J=$HOME/.local/share/semio/light-turns/jobs; free() { df -k /System/Volumes/Data | tail -1 | awk '{print int($4/1024)}'; }
[ "$id" = - ] || until [ -e $J/$id.result ]; do sleep 15; done
b=$(free); [ $b -ge 23552 ] || { echo "$(date +%T) NOT STARTED: $b MiB free"; exit 3; }
/bin/zsh $T/promote-together.sh "$@" & p=$!; low=$b; told=; while kill -0 $p 2>/dev/null; do f=$(free); [ $f -lt $low ] && low=$f; [ $f -lt 23040 ] && [ -z "$told" ] && { echo "$(date +%T) BELOW 22.5 GiB: $f MiB free, call $p"; told=1; }; sleep 2; done; wait $p; r=$?
echo "$(date +%T) would-promote exit $r | before $b, lowest $low, at the end $(free)"; sleep ${AFTER:-60}; echo "$(date +%T) DONE exit $r | free 60 s after: $(free) MiB"; exit $r
