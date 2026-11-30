#!/usr/bin/env bash
cd /home/deck/semio
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated"; export PUZZLE_COMPONENT_RELINK=1 PUZZLE_HUB_CODEGEN_UNITS=64
: > "$G/coord-guest.txt"
for i in 1 2 3 4 5 6; do
  repo capacity run --memory=4000 -- timeout 14400 bash "$T/lguest-build.sh" > "$G/coord-guest-$i.log" 2>&1; rc=$?
  echo "$(date +%H:%M) try $i rc=$rc $(grep -aE '^error(:|\[)|SIGTERM' "$G/coord-guest-$i.log"|tail -n2|tr '\n' ' '|cut -c1-200)" >> "$G/coord-guest.txt"
  [ $rc = 0 ] && break
  sleep 60
done
echo DONE >> "$G/coord-guest.txt"
