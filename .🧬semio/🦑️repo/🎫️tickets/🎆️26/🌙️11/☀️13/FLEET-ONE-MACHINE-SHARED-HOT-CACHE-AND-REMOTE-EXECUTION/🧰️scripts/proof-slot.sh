#!/bin/zsh
# 🎟️ Runs one heavy proof command (tsc, bun test, cargo, repo stage chain) only while it holds one of N host-wide proof slots, so lanes never starve a land of memory. Lanes named in $S/priority (one per line) may also take the reserved slot `p`. usage: proof-slot.sh <lane> <cmd...>
S=/Users/ueli/semio-wave-sp/.proof-slots; N=${PROOF_SLOTS:-6}; mkdir -p $S; lane=$1; shift
while true; do
  slots=($(seq 1 $N)); /usr/bin/grep -qx "$lane" $S/priority 2>/dev/null && slots=(p $slots)
  for i in $slots; do
    d=$S/$i; if mkdir $d 2>/dev/null; then echo "$lane $$ $(date +%H:%M:%S)" > $d/owner; trap "rm -rf $d" EXIT INT TERM; nice -n 15 "$@"; exit $?; fi
    o=$(awk '{print $2}' $d/owner 2>/dev/null); [ -n "$o" ] && ! kill -0 $o 2>/dev/null && rm -rf $d
  done
  /bin/sleep 15
done
