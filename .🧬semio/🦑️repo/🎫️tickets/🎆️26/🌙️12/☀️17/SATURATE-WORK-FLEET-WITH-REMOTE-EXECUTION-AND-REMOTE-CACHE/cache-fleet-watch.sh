#!/bin/sh
# Every 60 s: the cache health latency (20 plain probes), and the sums over all workers of the last 300 s of the offload decline and cache refusal series.
T=$(cd "$(dirname "$0")" && pwd)
G="$T/🗑️generated/cache-fleet"
mkdir -p "$G"
WORKERS=$(ls /Users/Shared/semio-store/v1/origins | grep '^g1-m')
while :; do
 echo "== $(date -u +%FT%TZ)" >> "$G/watch.log"
 bun "$T/health-timer.ts" http://192.168.178.70:6094/healthz 8 >> "$G/watch.log" 2>&1
 python3 "$T/ring-sum.py" $WORKERS >> "$G/watch.log" 2>&1
 sleep 50
done
