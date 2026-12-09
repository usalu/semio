#!/usr/bin/env bash
# 🦀️ Reruns one `repo cargo` invocation (in $CARGO_DIR, default repo root) while it exits 75 (live-tree churn), 76 (fresh process admission) or the scheduler lost its runner, raising each queued attempt to top priority; logs to $1.N.log, final code to $1.exit; the remaining arguments follow `repo cargo`.
log="$1"; shift
cd "${CARGO_DIR:-/Users/ueli/Documents/semio}" || exit 2
for i in $(seq 1 8); do
  repo cargo "$@" > "$log.$i.log" 2>&1 &
  pid=$!
  ( until grep -q "Queued in the scheduler" "$log.$i.log" 2>/dev/null || ! kill -0 $pid 2>/dev/null; do sleep 15; done; sleep 5
    k=$(repo scheduler status 2>&1 | grep -o "cargo --store=shared#[0-9a-f]*" | tail -1)
    [ -n "$k" ] && repo scheduler prioritize "$k" --priority=top --lang=en >/dev/null 2>&1 ) &
  wait $pid; code=$?
  echo "attempt $i exit $code" >> "$log.attempts"
  grep -q "scheduler lost the job runner" "$log.$i.log" && code=75
  [ "$code" -ne 75 ] && [ "$code" -ne 76 ] && break
  sleep 30
done
echo "$code" > "$log.exit"
