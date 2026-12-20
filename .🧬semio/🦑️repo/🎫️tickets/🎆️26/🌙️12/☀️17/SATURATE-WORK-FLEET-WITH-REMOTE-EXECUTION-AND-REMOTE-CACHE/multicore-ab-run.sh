#!/bin/sh
# usage: multicore-ab-run.sh WORKERS PORT : Apache Bench (C client) 300-way against the isolated server
cd "$(dirname "$0")/🗑️generated/multicore" || exit 1
W=$1; PORT=$2
T0=$(date +%s)000 SIGNATURE_WORKERS=$W bun ../../multicore-bench-server.ts $PORT 28 > abc-$W-server.log 2>&1 &
sleep 6
R=$(grep -o '/[^ ]*roots.json' abc-$W-server.log)
H=$(bun ../../multicore-ab-header.ts $R)
eval ab -k -q -n 60000 -c 300 $H "http://127.0.0.1:$PORT/semio/cas/$(printf 'ab%.0s' $(seq 1 32))" > abc-$W-ab.log 2>&1
grep -E "Requests per second|Failed|Non-2xx|  50%|  95%|  99%| 100%" abc-$W-ab.log
wait
tail -2 abc-$W-server.log | cut -c1-300
