#!/bin/sh
G="$(dirname "$0")"
rm -f "$G/retry.log"
for i in 1 2 3 4 5 6; do
  "$G/check.sh" > "$G/run.out" 2>&1
  if grep -qE 'Generated source producer|Script provider designation' "$G/run.out"; then echo "retry $i" >> "$G/retry.log"; sleep 90; continue; fi
  break
done
echo finished >> "$G/retry.log"
