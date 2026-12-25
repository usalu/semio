#!/bin/sh
# 🔬 Samples `repo remote-execution status` and hub processes every 30 s. Usage: offload-saturation-sample.sh OUTDIR [COUNT]
out=$1; n=${2:-21}; i=0
while [ $i -lt $n ]; do
  t=$(date +%H%M%S)
  repo remote-execution status > "$out/offload-saturation-status-$t.json" 2>/dev/null &
  ps -axo pid=,ppid=,pgid=,%cpu=,rss=,etime=,command= > "$out/offload-saturation-ps-$t.txt"
  i=$((i+1)); sleep 30
done
wait
