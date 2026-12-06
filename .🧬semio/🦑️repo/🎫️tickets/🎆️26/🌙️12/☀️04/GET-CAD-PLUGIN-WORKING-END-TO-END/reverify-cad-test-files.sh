#!/bin/sh
# Re-verifies the CAD plugin and dev CAD TS test files through repo test-file in batches of 10; retries batches on capacity refusal (exit 3 / "not run, waited") or warden kill (137).
ROOT=/Users/ueli/Documents/semio
T="$ROOT/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END"
G="$T/🗑️generated"
cd "$ROOT" || exit 1
rm -f "$G"/rv-batch-* "$G"/rv-*.exit "$G"/rv-*.log "$G"/rv-all.done
split -l 10 -d -a 1 "$G/reverify-candidates.txt" "$G/rv-batch-"
for b in "$G"/rv-batch-*; do
  n="${b##*rv-batch-}"
  attempt=0
  while :; do
    attempt=$((attempt + 1))
    files=$(cat "$b")
    set -f; IFS='
'; set -- $files; unset IFS
    repo test-file -- "$@" > "$G/rv-batch-$n.log" 2>&1
    code=$?
    set +f
    echo "$code" > "$G/rv-batch-$n.exit"
    if [ "$code" != 137 ] && [ "$code" != 3 ] && [ "$code" != 130 ] && ! grep -q "not run, waited" "$G/rv-batch-$n.log"; then
      echo "rv batch $n attempt $attempt exit $code" >> "$G/rv-retry.log"
      break
    fi
    echo "rv batch $n attempt $attempt transient exit $code; retrying" >> "$G/rv-retry.log"
    [ "$attempt" -ge 8 ] && break
    sleep 60
  done
done
echo done > "$G/rv-all.done"
