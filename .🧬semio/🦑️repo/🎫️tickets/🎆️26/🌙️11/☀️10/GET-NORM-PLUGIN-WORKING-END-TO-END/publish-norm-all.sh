#!/bin/sh
# usage: publish-norm-all.sh   (one shared five-component Norm publication closure; retries transient peer-churn failures)
cd /Users/ueli/Documents/semio || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END"
G="$T/🗑️generated/publish-2026-11-29"; mkdir -p "$G"
RETRY='SIGTERM|capacity deadline|timed out|Wächter|warden|source boundary|over its ceiling|concurrent|exited 75|artifact bytes or identity changed|loan deadline exhausted|cannot update the lock file|Descriptor emitter prerequisite build failed|roster changed|manifest changed'
n=0
while [ $n -lt 8 ]; do
  n=$((n+1))
  SEMIO_HOST_CAPACITY_PRIORITY=interactive SEMIO_COMPILER_PARALLELISM=1 repo capacity run --memory=2600 --cpu=1 -- repo "$T/native-exec.ts" "$PWD" "./$T/publish-norm-closure.ts" component norm norm-energy norm-eurocode norm-eurocode-materials norm-eurocode-structural > "$G/build-run$n.log" 2>&1
  rc=$?
  echo "$(date +%H:%M:%S) attempt $n rc=$rc" >> "$G/attempts.log"
  [ $rc -eq 0 ] && exit 0
  grep -qaE "$RETRY" "$G/build-run$n.log" || exit $rc
  sleep 30
done
exit 1
