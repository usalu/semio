#!/bin/sh
# usage: run-rust-queue.sh "<level>|<standard-dir>|<case-dir>|<name>"...   full run (contract, oracle, subject, parity) with retries on host-warden cancellations
D=$(dirname "$0")
G="$D/🗑️generated"
for item in "$@"; do
  level=$(echo "$item" | cut -d'|' -f1); s=$(echo "$item" | cut -d'|' -f2); c=$(echo "$item" | cut -d'|' -f3); n=$(echo "$item" | cut -d'|' -f4)
  tries=0
  while [ $tries -lt 6 ]; do
    tries=$((tries+1))
    "$D/run-norm-case.sh" "$level" run "$s" "$c" "$n"
    if grep -q "host-warden-cancelled\|ResourceLoanDeadlineExhausted\|Resource loan\|process.source.read-bytes-exceeded" "$G/$n.err"; then sleep 60; continue; fi
    break
  done
  echo "$n tries=$tries $(grep '^\[test\]' $G/$n.out | head -1)" >> "$G/rust-queue-summary.txt"
done
