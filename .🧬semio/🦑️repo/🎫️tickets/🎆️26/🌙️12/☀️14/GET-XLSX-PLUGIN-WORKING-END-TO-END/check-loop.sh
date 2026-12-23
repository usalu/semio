#!/bin/sh
# 🔂️ Repeats a check runner while the capacity gate refuses it, and stops as soon as Cargo itself gave a verdict. Usage: check-loop.sh <runner> <log>
runner=$1; log=$2; tries=0
while :; do
  tries=$((tries + 1)); sh "$runner"; code=$?
  [ $code -eq 0 ] && { echo "PASSED after $tries attempt(s) $(date +%T)"; exit 0; }
  if grep -qE '^error(\[E[0-9]+\])?:' "$log" && grep -qE 'could not compile|test failed|no matching package|failed to (parse|load|select)|lock file' "$log"; then echo "CARGO VERDICT $code after $tries attempt(s) $(date +%T)"; exit $code; fi
  echo "no verdict (exit $code) $(date +%T): $(tail -1 "$log" | cut -c1-300)"; [ $tries -ge 40 ] && exit 75; sleep 15
done
