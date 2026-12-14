#!/bin/sh
# usage: compare.sh <label> <check args...>; runs original (before) unless before file exists, then the new one with 1 and 4 workers, compares stdout
cd /Users/ueli/Documents/semio
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🗑️generated/sonnet-check-perf"; C="🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check"
label=$1; shift
B="repo tools exec bun --"
mkdir -p "$G/before" "$G/after"
if [ ! -s "$G/before/$label.txt" ] || ! grep -q "^✓\|^✗" "$G/before/$label.txt"; then
  s=$(date +%s); $B "$C/before-original.ts" "$@" > "$G/before/$label.txt" 2>/dev/null; echo "$label before $(($(date +%s)-s)) s" | tee -a "$G/timings.txt"
fi
for w in 1 4; do
  s=$(date +%s); $B "$C/🟦️.ts" "$@" --workers $w --no-progress > "$G/after/$label.w$w.txt" 2>"$G/after/$label.w$w.err"; e=$(($(date +%s)-s))
  if cmp -s "$G/before/$label.txt" "$G/after/$label.w$w.txt"; then r=IDENTICAL; else r=DIFFERENT; fi
  echo "$label after workers=$w ${e} s $r" | tee -a "$G/timings.txt"
done
