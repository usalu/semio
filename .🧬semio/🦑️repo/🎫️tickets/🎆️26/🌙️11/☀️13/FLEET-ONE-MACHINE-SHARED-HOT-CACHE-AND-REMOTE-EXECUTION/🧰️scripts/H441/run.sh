#!/bin/zsh
# usage: run.sh <label> <seconds> [env...]  -> starts serve + load, samples footprint every 30 s, stops own pids
BUN=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
HERE=${0:A:h}; T=${HERE:h}; OUT=${T:h}/🗑️generated/H441/$1; SECS=$2; shift 2
mkdir -p $OUT; export H441_DIR=$OUT/data H441_METRICS=$OUT/metrics.jsonl H441_LOAD_LOG=$OUT/load.jsonl H441_SECONDS=$SECS
for kv in "$@"; do export $kv; done
env $SERVE_ENV $BUN $HERE/serve.ts > $OUT/serve.out 2>&1 & SP=$!; echo $SP > $OUT/serve.pid
for i in {1..60}; do grep -q ready $OUT/serve.out 2>/dev/null && break; sleep 1; done
$BUN $HERE/load.ts > $OUT/load.out 2>&1 & LP=$!; echo $LP > $OUT/load.pid
for i in $(seq 1 $((SECS/30))); do sleep 30; echo "$(date +%s) $(footprint -p $SP 2>/dev/null | awk '/phys_footprint:/{print $2,$3; exit}')" >> $OUT/footprint.txt; done
kill $LP 2>/dev/null; kill $SP 2>/dev/null; sleep 2; kill -9 $SP 2>/dev/null
echo done > $OUT/done
