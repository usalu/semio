#!/bin/bash
# 🧪️ Measurements of variant D (C plus the camera memory): fallback-d.sh
cd "$(dirname "$0")" || exit 1; g=🗑️generated/graft; s=🗑️generated/site-fallback-d; rm -f $g/d-*.jsonl $g/d-*.png
for case in "2d wheel 4" "2d rapid 5" "2d fitbutton 1" "3d one 1"; do
  set -- $case
  ./fallback-cases.sh $s $1 $2 $3 $g/d-$1-$2.jsonl >/dev/null
  echo "== $case"; python3 -I fallback-c.py $g/d-$1-$2.jsonl
done
