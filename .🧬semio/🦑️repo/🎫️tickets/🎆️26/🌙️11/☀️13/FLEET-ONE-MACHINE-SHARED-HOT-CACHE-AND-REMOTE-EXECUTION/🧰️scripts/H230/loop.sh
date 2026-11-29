#!/bin/zsh
# usage: loop.sh <baseline pid> ; exits on event, appends a watch line every 10 min
cd /Users/ueli/Documents/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
G=.cache/f/graph-server
base=$1; last=0
while true; do
  now=$(date +%s)
  if (( now-last >= 600 )); then ( zsh "$T/🧰️scripts/H230/watch.sh" >> "$T/wave-1127/read-watch.md" & wp=$!; for k in 1 2 3 4 5 6; do kill -0 $wp 2>/dev/null || break; sleep 5; done; kill $wp 2>/dev/null ); last=$now; fi
  rec=$(python3 -c "import json;d=json.load(open('$G/read-record.json'));print(d['read'] or 0,d['status'])" 2>/dev/null)
  rp=${rec%% *}; st=${rec#* }
  [[ "$rp" != "$base" ]] && { echo "EVENT pid-change $base -> $rp $(date +%H:%M)"; exit 0; }
  [[ "$st" != "None" ]] && { echo "EVENT status $st $(date +%H:%M)"; exit 0; }
  kill -0 $base 2>/dev/null || { echo "EVENT pid-gone $(date +%H:%M)"; exit 0; }
  fw=$(grep -a '^\[graph-wave\]' $G/read.log | tail -1 | grep -a -o '"farm":{"workers":[0-9]*' | grep -o '[0-9]*$')
  [[ -z "$NOFARM" && -n "$fw" && "$fw" -gt 0 ]] && { echo "EVENT farm $fw $(date +%H:%M)"; exit 0; }
  fr=$(df -k .cache/b/g/m | tail -1 | awk '{print int($4/1024)}')
  (( fr < 1024 )) && { echo "EVENT image-full $fr $(date +%H:%M)"; exit 0; }
  sleep 30
done
