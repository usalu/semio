#!/bin/sh
# 🔁️ `native-green-persist-2026-11-28.sh <label> <cargo args...>`: repeats native-green-run until the log holds a real result (test result or a compile error), sleeping 5 minutes after capacity or infrastructure refusals; at most 40 rounds.
cd "$(dirname "$0")" || exit 1
G="$PWD/🗑️generated"
label="$1"; shift
r=0
while [ $r -lt 40 ]; do
  r=$((r+1))
  sh ./native-green-run-2026-11-28.sh "$label-r$r" "$@"
  if grep -aqE "^test result|^error\[E[0-9]+\]|could not compile" "$G"/g28-"$label-r$r"-a*.txt 2>/dev/null; then echo "PERSIST-DONE $label r$r" >> "$G/g28.attempts"; exit 0; fi
  sleep 300
done
echo "PERSIST-GAVEUP $label" >> "$G/g28.attempts"
