#!/bin/sh
# Polls the cache health every 300 ms; when a probe is silent for 800 ms, samples the cache process for 3 s into 🗑️generated/cache-fleet/stall-<time>.txt (at most one per 60 s).
T=$(cd "$(dirname "$0")" && pwd)
G="$T/🗑️generated/cache-fleet"
last=0
while :; do
 if ! curl -s -m 0.8 -o /dev/null http://192.168.178.70:6094/healthz; then
  now=$(date +%s)
  if [ $((now-last)) -ge 60 ]; then
   last=$now
   pid=$(lsof -nP -iTCP:6094 -sTCP:LISTEN -t | head -1)
   echo "$(date -u +%T) silent, sampling pid $pid" >> "$G/stall.log"
   sample "$pid" 3 -file "$G/stall-$(date -u +%H%M%S).txt" > /dev/null 2>&1
  fi
 fi
 sleep 0.3
done
