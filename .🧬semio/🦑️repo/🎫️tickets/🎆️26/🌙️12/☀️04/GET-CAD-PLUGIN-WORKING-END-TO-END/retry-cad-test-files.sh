#!/bin/sh
# Waits for the first runner to finish, then re-runs batch 0 (always) and any of batches 1-3 whose run hit a capacity timeout or interrupt, looping each until it actually runs.
ROOT=/Users/ueli/Documents/semio
T="$ROOT/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END"
G="$T/🗑️generated"
cd "$ROOT" || exit 1
while [ ! -f "$G/test-all.done" ]; do sleep 30; done
run_batch() {
  n="$1"
  attempt=0
  while :; do
    attempt=$((attempt + 1))
    files=$(cat "$G/cad-batch-$n")
    set -f; IFS='
'; set -- $files; unset IFS
    repo test-file -- "$@" > "$G/test-batch-$n.log" 2>&1
    code=$?
    set +f
    echo "$code" > "$G/test-batch-$n.exit"
    if [ "$code" != 130 ] && ! grep -q "not run, waited" "$G/test-batch-$n.log"; then
      echo "batch $n ran on attempt $attempt (exit $code)" >> "$G/retry-runner.log"
      return 0
    fi
    echo "batch $n attempt $attempt capacity-timeout or interrupt (exit $code); retrying" >> "$G/retry-runner.log"
    sleep 60
  done
}
needs_run() {
  n="$1"
  [ ! -f "$G/test-batch-$n.exit" ] && return 0
  [ "$(cat "$G/test-batch-$n.exit")" = 130 ] && return 0
  grep -q "not run, waited" "$G/test-batch-$n.log" && return 0
  return 1
}
for n in 1 2 3 0; do
  if [ "$n" = 0 ] || needs_run "$n"; then run_batch "$n"; fi
done
echo done > "$G/test-retry.done"
