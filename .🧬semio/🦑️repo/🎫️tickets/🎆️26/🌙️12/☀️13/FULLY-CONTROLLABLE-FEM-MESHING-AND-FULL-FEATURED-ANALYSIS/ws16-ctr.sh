#!/bin/sh
# ct.sh with retries while another agent's half-edited crate does not compile
out="$1"; shift
G="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️13/FULLY-CONTROLLABLE-FEM-MESHING-AND-FULL-FEATURED-ANALYSIS/🗑️generated/ws16"
n=0
while [ $n -lt 12 ]; do
  n=$((n+1))
  "$G/ct.sh" "$out" "$@"
  if grep -q "could not compile" "$G/$out.txt"; then sleep 90; else break; fi
done
