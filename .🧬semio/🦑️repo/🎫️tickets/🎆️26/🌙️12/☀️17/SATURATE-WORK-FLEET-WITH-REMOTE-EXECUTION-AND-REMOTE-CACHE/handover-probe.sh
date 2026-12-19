#!/bin/bash
T="$(cd "$(dirname "$0")" && pwd)"
G="$T/🗑️generated/handover"
mkdir -p "$G"
URL="http://192.168.178.70:6094/healthz"
while [ ! -f "$G/check.end" ]; do
  now=$(date -u +%FT%T.%3NZ)
  out=$(curl -s -o /dev/null -m 5 -w "%{http_code} %{time_total}" "$URL" 2>/dev/null || echo "000 5")
  echo "$now $out" >> "$G/cache-health.log"
  sleep 1
done
