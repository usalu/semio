#!/bin/bash
# 🧪️ Measurements of variant C (published host + zoom fix): fallback-c.sh
cd "$(dirname "$0")" || exit 1; g=🗑️generated/graft; s=🗑️generated/site-fallback-c; rm -f $g/c-*.jsonl $g/c-*.png
for case in "2d one 5" "2d rapid 5" "2d wheel 1" "2d fitbutton 1" "3d one 2"; do
  set -- $case
  ./fallback-cases.sh $s $1 $2 $3 $g/c-$1-$2.jsonl >/dev/null
  echo "== $case"; python3 -I fallback-c.py $g/c-$1-$2.jsonl
done
