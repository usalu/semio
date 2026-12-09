#!/bin/sh
# Holds one recursive FSEvents stream on <root>, SIGSTOPs it for <seconds>, samples fseventsd rss every 15 s, then kills it and samples 2 more minutes.
root="$1"; seconds="$2"; out="$3"; bun="$4"; here=$(dirname "$0")
"$bun" -e "require('fs').watch(process.argv[1],{recursive:true},()=>{});setInterval(()=>{},1e9)" "$root" & pid=$!
sleep 3; kill -STOP $pid; echo "stopped $pid $(date +%s)" >> "$out"
end=$(( $(date +%s) + seconds ))
while [ $(date +%s) -lt $end ]; do echo "$(date +%s) stopped $(ps -axo rss=,%cpu=,comm= | awk '/fseventsd$/{print $1,$2}')" >> "$out"; sleep 15; done
kill -KILL $pid; echo "killed $(date +%s)" >> "$out"
for i in 1 2 3 4 5 6 7 8; do echo "$(date +%s) after $(ps -axo rss=,%cpu=,comm= | awk '/fseventsd$/{print $1,$2}')" >> "$out"; sleep 15; done
