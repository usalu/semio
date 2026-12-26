#!/bin/bash
# 👀️ Reports a round of next-round.sh as it goes: bash next-watch.sh <label> host|guest|"host guest"; each new error headline once, then the end mark. Ends with the round.
O="$(cd "$(dirname "$0")" && pwd)/🗑️generated/live-tree/next"; shown="$(mktemp)"
while :; do
  for part in $2; do
    f="$O/$1-$part.log"; [ -f "$f" ] && [ ! "$f" -ot "$O" ] || [ -f "$f" ] || continue
    grep -a '^error' "$f" | sort -u | comm -13 "$shown" - > "$shown.new"
    if [ -s "$shown.new" ]; then echo "$1 $part: $(wc -l < "$shown.new" | tr -d ' ') new"; head -6 "$shown.new" | cut -c1-180; sort -u "$shown" "$shown.new" -o "$shown"; fi
  done
  last="${2##* }"; if grep -q "^$last" "$O/$1.done" 2>/dev/null; then cat "$O/$1.done"; exit; fi
  pgrep -f "next-(round|note-tests).sh.* $1( |$)" > /dev/null || { sleep 3; grep -q "^$last" "$O/$1.done" 2>/dev/null || echo "$1: the round process is gone without an end mark"; cat "$O/$1.done" 2>/dev/null; exit; }
  sleep 20
done
