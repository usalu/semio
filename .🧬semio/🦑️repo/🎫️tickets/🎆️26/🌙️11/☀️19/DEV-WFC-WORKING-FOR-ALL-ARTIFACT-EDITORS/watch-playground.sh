#!/bin/sh
# usage: watch-playground.sh <log> <port> <process pattern>
log=$1; port=$2; pattern=$3
while :; do
  code=$(curl -s -o /dev/null -m 3 -w '%{http_code}' "http://localhost:$port")
  [ "$code" = 200 ] && { echo "serving $port"; break; }
  pgrep -f "$pattern" >/dev/null || { echo "launch ended"; break; }
  grep -q '"level":"error"' "$log" && { echo "compiler error"; break; }
  sleep 15
done
grep -c '"reason":"compiler-artifact"' "$log"
grep '"level":"error"' "$log" | grep -o '"rendered":"[^"]*' | cut -c1-900 | sort -u | head -30
grep -v -e '^\[script\]' -e '^{"reason"' -e 'still running' -e 'läuft seit' "$log" | tail -25 | cut -c1-600
