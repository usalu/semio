#!/bin/sh
# Probes the cache health route every 2 s for N seconds: epoch, status, seconds.
out="$1"; seconds="${2:-960}"; end=$(( $(date +%s) + seconds ))
while [ "$(date +%s)" -lt "$end" ]; do
 printf '%s %s\n' "$(date -u +%H:%M:%S)" "$(curl -s -m 5 -o /dev/null -w '%{http_code} %{time_total}' http://192.168.178.70:6094/healthz)" >> "$out"
 sleep 2
done
echo done >> "$out"
