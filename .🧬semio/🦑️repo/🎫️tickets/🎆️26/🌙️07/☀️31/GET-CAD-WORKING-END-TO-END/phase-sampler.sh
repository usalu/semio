#!/bin/sh
# 📈️ Samples each second the charged footprint of the rustc named by <crate> and of every linker below it, to a TSV, until the pid ends.
# Usage: phase-sampler.sh <crate> <out.tsv>
crate=$1; out=$2; : > "$out"; n=0
while [ $n -lt 1500 ]; do
  r=$(pgrep -f "crate-name $crate " | head -1); l=$(pgrep -x ld; pgrep -x ld64; pgrep -x rust-lld; pgrep -x cc)
  rf=0; [ -n "$r" ] && rf=$(footprint -p "$r" 2>/dev/null | grep -m1 -oE 'Footprint: [0-9.]+ [KMG]B' | awk '{v=$2; if($3=="GB")v*=1024; if($3=="KB")v/=1024; print int(v)}')
  lf=0; for q in $l; do v=$(footprint -p "$q" 2>/dev/null | grep -m1 -oE 'Footprint: [0-9.]+ [KMG]B' | awk '{v=$2; if($3=="GB")v*=1024; if($3=="KB")v/=1024; print int(v)}'); lf=$((lf+${v:-0})); done
  [ -n "$r$l" ] && printf '%s\t%s\t%s\n' "$(date +%T)" "${rf:-0}" "${lf:-0}" >> "$out"
  n=$((n+1)); sleep 1
done
