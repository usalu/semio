#!/bin/zsh
# 📟️ Where the lane stands: status.sh [seconds] waits up to that long for a new line in `$GEN/log/runs.txt`, then prints the time, the last runs, the proofs by number of clean checks, and the suites.
source "${0:A:h}/env.sh"
n="$(wc -l < "$GEN/log/runs.txt")"; e=$(( $(date +%s) + ${1:-0} ))
while (( $(date +%s) < e )) && [[ "$(wc -l < "$GEN/log/runs.txt")" == "$n" ]]; do sleep 10; done
date +%H:%M; tail -${2:-3} "$GEN/log/runs.txt" | cut -c1-75
for f in "$GEN"/proof/*.txt; do a="${f:t:r}"; echo "$a $(grep -c -E '^gate exit 0 hard findings: 0|^scan exit 0|silhouette: OK|validate: 0 issues|sweep: 0 findings|^distance: .*largest [0-9]+%$|^check: exit 0 ✓|^matrix exit 0 .* 0 fail|^same file at the end: yes' "$f")"; done | awk '{c[$2]=c[$2]" "$1; n[$2]++} END {for (k in c) print n[k]" proofs with "k" of 9:"(k==9?"":c[k])}'
cut -c1-220 "$GEN/final/suites.txt" 2>/dev/null
