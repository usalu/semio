#!/usr/bin/env bash
cd "$(dirname "$0")/🗑️generated"
out=off13-milestones.log; log=off13-build.log; seen=""
mark() { case "$seen" in *"|$1|"*) ;; *) seen="$seen|$1|"; echo "$(date +%T) $1: $2" >> $out;; esac; }
while kill -0 "$1" 2>/dev/null; do
  rg -q "wasm-bindgen|Generating browser bindings" $log && mark bindgen "$(rg -m1 'wasm-bindgen|Generating browser bindings' $log | cut -c1-200)"
  rg -q "^(error|Failed|Refus|.*exit code 75)" $log && mark error "$(rg -m1 '^(error|Failed|Refus|.*exit code 75)' $log | cut -c1-200)"
  rg -q "wasm build done|Verified|owned .* consumed" $log && mark done "$(rg -m1 'wasm build done|owned .* consumed' $log | cut -c1-200)"
  rg -q "danger|swap-ceiling|cancelled" $log && mark cancelled "$(rg -m1 'danger|swap-ceiling|cancelled' $log | cut -c1-200)"
  sleep 5
done
echo "$(date +%T) exited: $(tail -1 $log | cut -c1-200)" >> $out
