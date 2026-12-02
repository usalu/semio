#!/bin/zsh
# usage: run.sh <lane> <command...>   runs the command while holding one of N machine-wide land-check slots
N=${LAND_SLOTS:-3}; D=$HOME/.cache/semio/land-slots; mkdir -p $D; L=$1; shift
while true; do
  [ -e $D/pause ] && [ $(( $(date +%s) - $(stat -f %m $D/pause) )) -lt 2700 ] && { sleep 20; continue; }
  for i in $(seq 1 $N); do
    S=$D/slot-$i
    if mkdir $S 2>/dev/null; then echo $$ > $S/pid; echo $L > $S/lane; trap "rm -rf $S" EXIT INT TERM; "$@"; exit $?; fi
    p=$(cat $S/pid 2>/dev/null); [ -n "$p" ] && ! kill -0 $p 2>/dev/null && rm -rf $S
  done
  sleep 20
done
