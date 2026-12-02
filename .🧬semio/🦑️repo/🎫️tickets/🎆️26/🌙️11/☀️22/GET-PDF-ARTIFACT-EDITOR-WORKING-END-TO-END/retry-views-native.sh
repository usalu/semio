#!/bin/sh
# usage: retry-views-native.sh LOG FILTER... (reruns the PDF test while the build refuses a churning source snapshot, at most 12 times)
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
log=$1; shift
n=0
while [ "$n" -lt 12 ]; do
  n=$((n+1))
  while pgrep -x cargo >/dev/null || pgrep -x rustc >/dev/null; do sleep 30; done
  sh "$here/run-test.sh" "$log" "$@"
  grep -q "kept changing in all\|stamps moved again" "$log" || break
  sleep 60
done
