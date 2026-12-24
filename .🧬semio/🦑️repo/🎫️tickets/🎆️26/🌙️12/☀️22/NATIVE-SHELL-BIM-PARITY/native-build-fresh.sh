#!/bin/sh
# usage: native-build-fresh.sh <log-prefix> <cargo args...>; starts a new repo process per attempt, because a rerun inside one process keeps a retired memory grant (growth-grant-rerun-1222.md)
prefix=$1; shift
export SEMIO_LANGUAGE=en SEMIO_OFFLOAD_FLEET_SLOTS=0
for n in 1 2 3 4 5 6 7 8; do
  log="$prefix$n.log"
  repo cargo --store=shared --configuration=prototype -- "$@" > "$log" 2>&1 &
  pid=$!
  while kill -0 $pid 2>/dev/null; do
    grep -aq 'running the build again' "$log" && { echo "attempt $n: starting fresh $(date +%T)"; kill -TERM $pid; break; }
    sleep 5
  done
  wait $pid; status=$?
  grep -aq 'running the build again' "$log" || { echo "exit $status attempt $n $(date)"; exit $status; }
  sleep 5
done
exit 75
