#!/bin/sh
for t in "$@"; do
  s=$(date +%s); echo "== $t"; repo capacity run --memory=2048 --language=en -- repo run "$t" --language=en; echo "== $t exit $? in $(( $(date +%s) - s )) s"
done
