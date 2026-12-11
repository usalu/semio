#!/usr/bin/env bash
cd "$(dirname "$0")"
for i in 1 2 3 4 5 6 7 8 9 10 11 12; do
  bash pq-test.sh "$@"
  rc=$(tail -1 "🗑️generated/pq-$LABEL.log")
  echo "attempt $i $rc" >> "🗑️generated/pq-retry-$LABEL.txt"
  [ "$rc" = "rc=0" ] && exit 0
  grep -q "^error: could not compile\|^error\[" "🗑️generated/pq-$LABEL.log" || exit 1
  sleep 90
done
