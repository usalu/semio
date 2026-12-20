#!/bin/sh
# usage: multicore-live-hammer.sh TAG PROCS PER SECONDS : signed misses against the live cache from PROCS processes
cd "$(dirname "$0")/🗑️generated/multicore" || exit 1
TAG=$1; N=$2; PER=$3; SEC=$4
i=0; for t in a b c d e f; do i=$((i+1)); [ $i -gt $N ] && break; HOST=192.168.178.70 INSTANCE=main bun ../../multicore-bench-client.ts 6094 live-roots.json $PER $SEC $TAG$t > live-$TAG-$t.log 2>&1 & done
wait; cat live-$TAG-*.log | grep -v '^slow' | grep '^{'; cat live-$TAG-*.log | grep '^slow' | cut -c1-300
