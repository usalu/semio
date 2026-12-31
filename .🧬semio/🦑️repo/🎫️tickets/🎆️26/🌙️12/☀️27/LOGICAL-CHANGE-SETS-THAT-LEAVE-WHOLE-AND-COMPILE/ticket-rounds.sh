#!/bin/zsh
# usage: ticket-rounds.sh <g1-m21> ... ; one pass: for each machine a fresh list of its unsent ticket files (tickets-now.py), then batches of at most 100 (late-batch-land.py, all its checks) until nothing more is due; stops everything at the first fault. One line per batch goes into ticket-batches.md.
C="${0:A:h}"; cd "$C"; export SEMIO_REPO_SELF_REINSTALL=off; W="coordinating session, 31 December 2026, 19:24 and 19:35: ticket files of g1-m18, g1-m21, g1-m15, repeated"
med() { python3 -I -c "
import json,sys,statistics as s
r=[json.loads(l) for l in open('🗑️generated/rounds-2026-12-31-evening.jsonl')];r=[x['seconds'] for x in r if x['machine']==sys.argv[1]][-4:];print(', '.join(str(round(x)) for x in r))" $1; }
for m in "$@"; do
 L=~/.local/share/semio/${m#g1-}-tickets-now.json; nice -n 19 python3 -I tickets-now.py $m $L || { echo "$(date +%T) $m: no whole list, left out"; continue; }
 for i in 1 2 3 4 5; do
  o=$(python3 -u -I late-batch-land.py $m $L --max=100 "--word=$W" 2>&1); c=$?; echo "$o" | grep -E "could go|STAYS|LANDED|keeps|NOTHING|STOP:|WHOLE" | sed 's/| word.*//' | cut -c1-420
  n=$(echo "$o" | grep -oE "LANDED [0-9]+ of" | grep -oE "[0-9]+"); [ -n "$n" ] && echo "| $(echo "$o" | grep LANDED | cut -c1-8) | $m | $n | $(med $m) | |" >> ticket-batches.md
  [ $c -eq 3 ] && { echo "STOPPED"; exit 3; }; [ $c -ne 0 ] && break; [ -z "$n" ] && break; [ "$n" -lt 100 ] && break
 done
done
