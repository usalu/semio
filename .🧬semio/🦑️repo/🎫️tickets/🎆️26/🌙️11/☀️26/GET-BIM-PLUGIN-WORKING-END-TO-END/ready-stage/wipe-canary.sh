#!/bin/sh
# Watches a canary in the shared runtime root; when it vanishes, records who runs at that moment.
D=/var/folders/zk/kt3thf0d7s7_gbr1bmth065w0000gn/T/semio-repo/501
OUT="$1"
while [ -e "$D/canary-a" ]; do sleep 0.3; done
{ date; ls -laT "$D/.." "$D" 2>&1; ps -axo pid,ppid,lstart,etime,command | grep -E "bun|cargo|rustc|repo|node|go " | grep -v grep | cut -c1-400; } > "$OUT"
