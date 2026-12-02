#!/bin/sh
# usage: run-each-law.sh BINARY OUTPREFIX [filter]
cd "/Users/ueli/Documents/semio/✏️s/🧑‍💻dev/🧩️composition/📦️packages/🦀️rust" || exit 1
B="$1"; O="$2"; : > "$O.summary"
"$B" --list 2>/dev/null | grep ': test$' | sed 's/: test$//' | grep -- "${3:-.}" | while read -r t; do
  start=$(date +%s)
  "$B" --exact "$t" --nocapture --test-threads=1 > "$O.$(echo "$t" | sed 's/.*:://').log" 2>&1
  rc=$?
  echo "$rc $(( $(date +%s)-start ))s $t" >> "$O.summary"
done
