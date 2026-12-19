#!/bin/sh
# 📏️ Prints every text block that lies between two frame rules with its air above and below in points (288 dpi): gaps.sh <png-dir> [x0] [x1]
for f in "$1"/p0[2-9].png; do
  echo "== $(basename "$f")"
  swift "$(dirname "$0")/rows.swift" "$f" "${2:-1600}" "${3:-1950}" | awk '
    { split($2,a,"-"); k=$1; s=a[1]; e=a[2]
      if (k=="R") { if (blk && pk=="T") printf "  text @%d: above %.2f below %.2f lines %d\n", ts, (ts-re-1)/4, (s-te-1)/4, n; re=e; blk=1; n=0 }
      else { if (pk=="R") { ts=s } ; te=e; n++ }
      pk=k }'
done
