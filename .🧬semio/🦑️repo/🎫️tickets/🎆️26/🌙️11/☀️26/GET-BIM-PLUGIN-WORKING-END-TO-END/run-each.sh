#!/bin/sh
BUN=$(cat "$1/🗑️generated/bun-path.txt"); cd "$2"; out="$1/🗑️generated/$3"; : > "$out"
while read f; do
  r=$(timeout 150 "$BUN" test "$f" 2>&1 | grep -E "^ *[0-9]+ (pass|fail)$" | tr -s ' \n' ' ')
  echo "$f | ${r:-NORESULT}" >> "$out"
done < "$1/🗑️generated/land-tests-list.txt"
echo DONE >> "$out"
