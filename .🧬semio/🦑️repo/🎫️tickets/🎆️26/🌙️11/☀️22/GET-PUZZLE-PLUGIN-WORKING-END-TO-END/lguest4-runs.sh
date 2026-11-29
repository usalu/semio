#!/usr/bin/env bash
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated"; bin="$G/lguest4-bin-${1:-b9}"; export RUST_MIN_STACK=134217728
out="$G/lguest4-runs.txt"; : > "$out"
for t in 1 4 default; do for i in 1 2 3; do
 if [ $t = default ]; then timeout 300 "$bin" > "$G/r4g-$t-$i.txt" 2>&1; else timeout 300 "$bin" --test-threads=$t > "$G/r4g-$t-$i.txt" 2>&1; fi
 rc=$?
 echo "threads=$t run=$i rc=$rc $(grep 'test result' "$G/r4g-$t-$i.txt" | cut -c1-70) failed: $(grep -E '^test .*FAILED' "$G/r4g-$t-$i.txt" | sed 's/.*:://;s/ \.\.\..*//' | tr '\n' ' ')" >> "$out"
done; done
echo done >> "$out"
