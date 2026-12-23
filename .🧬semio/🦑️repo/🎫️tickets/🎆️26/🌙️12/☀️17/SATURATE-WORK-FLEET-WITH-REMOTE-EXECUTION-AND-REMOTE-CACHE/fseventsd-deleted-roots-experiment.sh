#!/bin/sh
# 40 clients, each on its own directory that is then deleted, while 40,000 create/unlink pairs run beside them. usage: fseventsd-deleted-roots-experiment.sh <workdir>
work=$1; pid=$(pgrep -x fseventsd); mem() { top -l 1 -stats pid,mem,ports -pid "$pid" | tail -1 | awk '{print $2" ports="$3}'; }
mkdir -p "$work/busy"; cc -O2 -o "$work/client" "$(dirname "$0")/fseventsd-growth-client.c" -framework CoreServices || exit 1
echo "start=$(mem)"; pids=""; i=0
while [ $i -lt 40 ]; do mkdir "$work/root$i"; "$work/client" "$work/root$i" 2>/dev/null & pids="$pids $!"; i=$((i+1)); done
sleep 3; echo "attached=$(mem)"; rm -rf "$work"/root*; sleep 3; echo "roots_deleted=$(mem)"
for r in 1 2 3 4; do python3 -I -c 'import os,sys
for i in range(10000):
  p=f"{sys.argv[1]}/{sys.argv[2]}-{i}-"+"x"*80
  open(p,"w").close(); os.unlink(p)' "$work/busy" $r; sleep 5; echo "after_round=$r $(mem)"; done
kill $pids; sleep 5; echo "killed=$(mem)"; rm -rf "$work"
