#!/bin/sh
# usage: multicore-ab.sh WORKERS PORT SECONDS CLIENTS PER_CLIENT
cd "$(dirname "$0")/🗑️generated/multicore" || exit 1
W=$1; PORT=$2; SEC=$3; CL=${4:-3}; PER=${5:-100}
SIGNATURE_WORKERS=$W bun ../../multicore-bench-server.ts $PORT $((SEC+14)) > ab-$W-server.log 2>&1 &
sleep 6
R=$(grep -o '/[^ ]*roots.json' ab-$W-server.log)
i=0; for t in a b c d e f; do i=$((i+1)); [ $i -gt $CL ] && break; bun ../../multicore-bench-client.ts $PORT $R $PER $SEC $t > ab-$W-client-$t.log 2>&1 & done
wait
echo "== workers=$W"; cat ab-$W-client-*.log | grep '^{'
