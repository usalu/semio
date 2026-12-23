#!/bin/sh
# 👀️ Watches the cache server's hand-over after a landing: prints every change of the listening process and of the health answer, and the longest time without a 200: cache-hits-watch-serve.sh <url> <port> <seconds>
url=$1 port=$2 end=$(($(date +%s) + $3))
last="" bad=0 worst=0 n=0
while [ "$(date +%s)" -lt "$end" ]; do
  code=$(curl -s -o /dev/null -m 3 -w '%{http_code}' "$url/healthz")
  if [ $((n % 5)) = 0 ]; then pid=$(lsof -nP -iTCP:"$port" -sTCP:LISTEN -t 2>/dev/null | tr '\n' ' '); fi
  if [ "$code" = 200 ]; then bad=0; else
    [ "$bad" = 0 ] && bad=$(date +%s)
    gap=$(($(date +%s) - bad + 2))
    [ "$gap" -gt "$worst" ] && worst=$gap
  fi
  now="listener ${pid:-none}health $code"
  [ "$now" != "$last" ] && echo "$(date +%T) $now"
  last=$now n=$((n + 1))
  sleep 2
done
echo "$(date +%T) watch over; longest time without a 200: about $worst s; $last"
