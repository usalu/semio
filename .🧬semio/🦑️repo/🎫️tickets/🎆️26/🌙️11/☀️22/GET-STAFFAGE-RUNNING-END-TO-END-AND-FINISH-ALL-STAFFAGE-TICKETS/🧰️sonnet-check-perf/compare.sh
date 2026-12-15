#!/bin/sh
# usage: compare.sh <label> <check args...>: runs the original check once (kept in before/), then the new one with 1 and 4 workers, compares stdout, logs wall and cpu seconds
cd /Users/ueli/Documents/semio
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🗑️generated/sonnet-check-perf"; C="🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check"
label=$1; shift
B="repo tools exec bun --"
mkdir -p "$G/before" "$G/after"
cpu() { awk '/^user|^sys/ {s+=$2} END {printf "%.0f", s}' "$1"; }
if ! grep -q "^✓\|^✗" "$G/before/$label.txt" 2>/dev/null; then
  s=$(date +%s); /usr/bin/time -p $B "$C/before-original.ts" "$@" > "$G/before/$label.txt" 2>"$G/before/$label.time"; echo "$label before wall $(($(date +%s)-s)) s cpu $(cpu "$G/before/$label.time") s" | tee -a "$G/timings.txt"
fi
for w in 1 4; do
  s=$(date +%s); /usr/bin/time -p $B "$C/🟦️.ts" "$@" --workers $w --no-progress > "$G/after/$label.w$w.txt" 2>"$G/after/$label.w$w.err"; e=$(($(date +%s)-s))
  grep -v "^\[tools\]" "$G/after/$label.w$w.txt" > "$G/after/$label.w$w.f" 
  if cmp -s "$G/before/$label.txt" "$G/after/$label.w$w.f"; then r=IDENTICAL; else r=DIFFERENT; fi
  echo "$label after workers=$w wall ${e} s cpu $(cpu "$G/after/$label.w$w.err") s $r" | tee -a "$G/timings.txt"
done
