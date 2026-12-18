#!/bin/sh
# 🏋️ Usage: run.sh <label> <binary> <mode: full|weak> [driver args…]. Serves the proctor on 8795 like production over a fresh data directory, plays the driver, stops it.
# weak: one tokio worker thread, one blocking thread's worth of parallelism, background QoS (efficiency cores on Apple silicon).
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../../../../../../../.." && pwd)
label=$1; binary=$2; mode=$3; shift 3
out=$(cd "$here/../🗑️generated/load" && pwd)
data="$out/data-$label"
rm -rf "$data"; mkdir -p "$data"
env PROCTOR_PORT=8795 PROCTOR_BIND=127.0.0.1 PROCTOR_MODE=production PROCTOR_ALLOWED_ORIGINS=https://quizzes.capacity.test PROCTOR_TRUSTED_FORWARDING=proxy PROCTOR_DATA="$data" PROCTOR_COURSE="$root/🎓️teaching/🏛️architecture/📚️course/🔣️.json" \
  ${PROCTOR_EXTRA:-X=1} $( [ "$mode" = weak ] && echo TOKIO_WORKER_THREADS=1 || echo Y=1 ) \
  $( [ "$mode" = weak ] && echo taskpolicy -b ) "$binary" serve > "$out/proctor-$label.log" 2>&1 &
shell=$!
for i in $(seq 1 100); do curl -fs -H 'x-forwarded-proto: https' http://127.0.0.1:8795/instance >/dev/null && break; sleep 0.3; done
pid=$shell
echo "proctor pid $pid ($mode)"
code=0
node --experimental-transform-types --no-warnings "$here/driver.ts" --base http://127.0.0.1:8795 --pid "$pid" --data "$data" --label "$label" --out "$out/$label.json" "$@" > "$out/$label.txt" 2>&1 || code=$?
cat "$out/$label.txt"
echo "driver exit $code"
kill "$shell" 2>/dev/null || true; kill "$pid" 2>/dev/null || true
sleep 1
ls -la "$data" | tee -a "$out/$label.txt"
