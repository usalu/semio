#!/bin/bash
# usage: play-fanout-queue.sh "<workers>" <list-file>; passes are dealt round robin, each worker runs its own passes one at a time; results: 🗑️generated/fanout/results.tsv (pass worker seconds exit)
H="$(cd "$(dirname "$0")" && pwd)"; W=($1); LIST="$2"; R="$H/🗑️generated/fanout/results.tsv"; n=${#W[@]}
for i in "${!W[@]}"; do
 w=${W[$i]}
 ( awk -v n=$n -v i=$i '(NR-1)%n==i' "$LIST" | while read -r t; do
   S=$(date +%s); "$H/play-fanout-one.sh" "$w" "@semio-tech/semio-tech-play:component-pass-$t"; L="$H/🗑️generated/fanout/component-pass-$t-$w.log"; ex=$(tail -1 "$L" | sed -E 's/exit ([0-9]+).*/\1/'); printf '%s\t%s\t%s\t%s\n' "$t" "$w" "$(( $(date +%s)-S ))" "$ex" >> "$R"
 done ) &
 sleep 2
done; wait
