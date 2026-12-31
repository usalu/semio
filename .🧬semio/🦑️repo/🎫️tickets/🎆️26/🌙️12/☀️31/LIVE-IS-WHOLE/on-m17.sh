#!/bin/sh
# 🥇️ One carried check on g1-m17 through first-free.py, repeated up to five times when it was refused (2), nothing ran in the 45 s window (130) or none was free (3, 5). The source must be in the store. Waits while another job of ours is meant for g1-m17. Usage: sh on-m17.sh <name> <workspace> <crates> <lib|tests> <digest>
D="$(cd "$(dirname "$0")" && pwd)"; cd "${D%/.🧬semio/*}" || exit 9; L="$D/🗑️generated/carried-$1-$4.log"; i=1
while [ $i -le 5 ]; do
  while ps -axo args | grep -E 'm17-sent\.sh|first-free\.py|one-job-past-a-mark\.py' | grep -vE 'grep|zsh -c' | grep -q .; do sleep 20; done
  sh "$D/disk-of-m17.sh" || { echo "$1 not started: too little free disk or an old record"; exit 4; }
  M="$D/🗑️generated/stopped-$1"; rm -f "$M" "$M.over"; python3 -I "$D/watch-m17.py" "$1" "$D/🗑️generated/watch-$1.log" "$M" & 
  python3 -I "$D/../../☀️27/RAISE-DEMAND-AND-SPEED-OF-REMOTE-EXECUTION-AND-THE-REMOTE-CACHE/first-free.py" 60 "$D/🗑️generated/first-free-$1.log" -- sh "$D/carried.sh" "$1" "$2" "$3" "$4" @MACHINE@ "$5" | tail -1; r=$(grep -oE '^EXIT [0-9]+' "$L" | tail -1)
  touch "$M.over"; [ -f "$M" ] && { echo "$1 ended by the disk limit"; exit 4; }
  grep -q "LIMIT:" "$D/🗑️generated/first-free-$1.log" && { echo "$1 ended by a limit"; exit 4; }
  echo "$(date +%T) $1 try $i: $r"; case "$r" in "EXIT 0"|"EXIT 1"|"EXIT 101") exit 0;; esac; i=$((i+1)); sleep 15
done; exit 1
