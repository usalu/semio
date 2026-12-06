#!/bin/sh
# full runs (contract, oracle, subject, parity), one at a time, retrying while the host or the shared tree refuses the build
D=$(dirname "$0"); G="$D/🗑️generated"
for item in "$@"; do
  level=$(echo "$item" | cut -d'|' -f1); s=$(echo "$item" | cut -d'|' -f2); c=$(echo "$item" | cut -d'|' -f3); n=$(echo "$item" | cut -d'|' -f4)
  tries=0
  while [ $tries -lt 60 ]; do
    tries=$((tries+1))
    "$D/run-norm-case-granted.sh" "$level" run "$s" "$c" "$n"
    if grep -q "host-warden-cancelled\|ResourceLoanDeadlineExhausted\|read-bytes-exceeded\|unresolved-module\|No such file" "$G/$n.err" || ! grep -q '^\[test\]' "$G/$n.out"; then sleep 120; continue; fi
    break
  done
  echo "$n tries=$tries $(grep '^\[test\]' $G/$n.out | head -1)" >> "$G/rust-queue-summary.txt"
done
