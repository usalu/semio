#!/bin/bash
# 🔟️ Ten single 2D drags with the short trace; stops at the second failure that lost no tick, and above 2.7 GB of swap: pill-ten.sh <site> <name>
cd "$(dirname "$0")" || exit 1
bare=0
for i in 1 2 3 4 5 6 7 8 9 10; do
  ./pill-pair.sh "$1" "$2" "$i" 1 none > /dev/null; [ $? -ne 3 ] || exit 3
  line="$(python3 -I pill-lost.py "🗑️generated/$2-$i") | $(python3 -I pill-drawn.py "🗑️generated/$2-$i" | cut -d" " -f2-)"
  echo "$line discarded=$(grep -c 'host effect(s) of\|effects\? of .* discarded' "🗑️generated/$2-$i.jsonl")"
  case "$line" in *" lost ticks 0 "*"| not drawn"*) bare=$((bare + 1)); [ "$bare" -ge 2 ] && { echo "STOP: two failures without lost ticks"; exit 2; } ;; esac
done
