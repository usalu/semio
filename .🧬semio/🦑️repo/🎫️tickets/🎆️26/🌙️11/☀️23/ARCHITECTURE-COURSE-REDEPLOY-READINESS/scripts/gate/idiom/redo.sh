#!/bin/sh
cd "$(dirname "$0")"
: > redo.txt
for m in "?show=peak" "?show=everything"; do
 for vp in 375x812 768x1024; do
  [ "$m" = "?show=everything" ] && [ "$vp" = 375x812 ] && continue
  for sc in light dark; do ./one.sh "$m" $vp $sc >> redo.txt; done
 done
done
echo DONE >> redo.txt
