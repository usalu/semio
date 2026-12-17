#!/bin/sh
# usage: ws22-retry.sh <3d|2d> <outname> <cargo test args...>  — retries while another agent's test exe holds the link target (link.exe 1104)
lane="$1"; out="$2"; shift; shift
G="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️13/FULLY-CONTROLLABLE-FEM-MESHING-AND-FULL-FEATURED-ANALYSIS/🗑️generated/ws22"
for attempt in 1 2 3 4 5 6; do
  "$(dirname "$0")/ws22-ct.sh" "$lane" "$out" "$@"
  if ! grep -q "linking with .link.exe. failed: exit code: 1104" "$G/$out.txt"; then break; fi
  sleep 60
done
