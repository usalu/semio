#!/usr/bin/env bash
# 🔁️ Reruns `repo run <target>` while it exits 75 (live-tree churn) or 76 (fresh process admission), up to $3 attempts; logs to $2.N.txt, final code to $2.exit.
target="$1"; log="$2"; attempts="${3:-8}"
cd /Users/ueli/Documents/semio || exit 2
for i in $(seq 1 "$attempts"); do
  repo run "$target" > "$log.$i.txt" 2>&1; code=$?
  echo "attempt $i exit $code" >> "$log.attempts"
  [ "$code" -ne 75 ] && [ "$code" -ne 76 ] && break
  sleep 60
done
echo "$code" > "$log.exit"
