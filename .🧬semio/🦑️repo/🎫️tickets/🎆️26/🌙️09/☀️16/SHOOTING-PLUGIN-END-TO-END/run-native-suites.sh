#!/bin/sh
# 🧪 Runs the native Shooting suites and repeats only runs that lost their capacity grant.
T="$(cd "$(dirname "$0")" && pwd)"
cd "$T/../../../../../../.." || exit 1
L="$T/🗑️generated/native-suites.log"
n=1
while [ $n -le 3 ]; do
  SEMIO_UNIT_CACHE_REMOTE=off repo --language=en capacity run --memory=1500 -- repo --language=en cargo --store=shared --configuration=prototype -- test --no-fail-fast --manifest-path "✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/Cargo.toml" -p semio-s-artifact-shooting-shooting -p semio-s-artifact-shooting-shooting-shooting -p semio-s-artifact-shooting-shooting-tests --lib > "$L" 2>&1
  echo "attempt $n exit $?"
  grep -q "Tool execution failed: Custody" "$L" || break
  n=$((n + 1))
done
grep -aE "^error|test result|FAILED|failed$|Tool execution" "$L" | cut -c1-240 | head -80
