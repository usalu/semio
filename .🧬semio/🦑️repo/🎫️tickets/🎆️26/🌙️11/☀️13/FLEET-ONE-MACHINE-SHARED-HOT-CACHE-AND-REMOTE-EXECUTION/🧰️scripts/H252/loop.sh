#!/bin/zsh
cd /Users/ueli/Documents/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
S="$T/🧰️scripts/H252"; G=.cache/f/graph-server; EV="$S/events.txt"
base=$1; last=0; laststop=""; lowfree=0
while true; do
  now=$(date +%s)
  if (( now-last >= 600 )); then ( zsh "$S/watch.sh" >> "$T/wave-1127/read-watch.md" & wp=$!; for k in 1 2 3 4 5 6; do kill -0 $wp 2>/dev/null || break; sleep 5; done; kill $wp 2>/dev/null ); last=$now; fi
  rec=$(python3 -c "import json;d=json.load(open('$G/read-record.json'));print(d['read'] or 0,d['status'])" 2>/dev/null)
  rp=${rec%% *}; st=${rec#* }
  [[ "$rp" != "$base" ]] && { echo "$(date +%H:%M:%S) pid-change $base -> $rp status=$st stop=$(head -c 400 $G/read-stop.json 2>/dev/null)" >> $EV; base=$rp; }
  [[ "$st" != "None" ]] && echo "$(date +%H:%M:%S) status $st pid=$rp" >> $EV
  sm=$(stat -f %m $G/read-stop.json 2>/dev/null)
  [[ -n "$sm" && "$sm" != "$laststop" ]] && { laststop=$sm; echo "$(date +%H:%M:%S) read-stop.json changed: $(head -c 600 $G/read-stop.json)" >> $EV; }
  fr=$(df -k .cache/b/g/m | tail -1 | awk '{print int($4/1024)}')
  (( fr < 1024 && lowfree == 0 )) && { lowfree=1; echo "$(date +%H:%M:%S) image-full $fr MiB" >> $EV; }
  if [[ "$st" != "None" ]]; then sleep 60; fi
  sleep 30
done
