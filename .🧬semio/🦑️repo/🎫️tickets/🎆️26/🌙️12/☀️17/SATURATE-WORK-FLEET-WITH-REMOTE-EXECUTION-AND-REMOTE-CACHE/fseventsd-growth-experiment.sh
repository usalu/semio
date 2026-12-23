#!/bin/sh
# Measures fseventsd footprint around one client behaviour. usage: fseventsd-growth-experiment.sh <mode: drain|stop|block> <clients> <files> <workdir>
mode=$1; clients=$2; files=$3; work=$4
pid=$(pgrep -x fseventsd); mem() { top -l 1 -stats pid,mem -pid "$pid" | tail -1 | awk '{print $2}'; }
mkdir -p "$work/watched"; cc -O2 -o "$work/client" "$(dirname "$0")/fseventsd-growth-client.c" -framework CoreServices || exit 1
echo "mode=$mode clients=$clients files=$files start=$(mem)"
pids=""; i=0; while [ $i -lt "$clients" ]; do if [ "$mode" = block ]; then "$work/client" "$work/watched" block 2>"$work/client$i.log" & else "$work/client" "$work/watched" 2>"$work/client$i.log" & fi; pids="$pids $!"; i=$((i+1)); done
sleep 3; echo "attached=$(mem)"
[ "$mode" = stop ] && kill -STOP $pids
round=0; while [ $round -lt 4 ]; do
  python3 -I -c 'import os,sys
d,n,r=sys.argv[1],int(sys.argv[2]),sys.argv[3]
for i in range(n):
  p=f"{d}/r{r}-{i:07d}-" + "x"*80
  open(p,"w").close(); os.unlink(p)' "$work/watched" "$files" $round
  sleep 5; round=$((round+1)); echo "after_round=$round mem=$(mem) last=$(tail -1 "$work/client0.log")"
done
[ "$mode" = stop ] && kill -CONT $pids; sleep 3; echo "resumed=$(mem) last=$(tail -1 "$work/client0.log")"
kill $pids; sleep 5; echo "killed=$(mem)"
rm -rf "$work"
