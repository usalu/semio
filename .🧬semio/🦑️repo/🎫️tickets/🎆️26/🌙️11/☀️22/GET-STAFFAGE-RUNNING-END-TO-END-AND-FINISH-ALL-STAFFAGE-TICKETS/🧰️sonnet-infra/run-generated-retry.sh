#!/bin/sh
for t in "$@"; do
  s=$(date +%s); r=0; echo "== $t"
  while :; do
    out=$(repo capacity run --memory=2048 --language=en -- repo run "$t" --language=en 2>&1); code=$?
    echo "$out" | tail -n 3
    if [ $code -ne 0 ] && echo "$out" | grep -q "could give out only"; then r=$((r+1)); echo "== $t grant refused, retry $r"; sleep 120; continue; fi
    break
  done
  echo "== $t exit $code in $(( $(date +%s) - s )) s retries $r"
done
