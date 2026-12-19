#!/bin/sh
cd "$(dirname "$0")"
: > all.txt
for mode in "" "?show=peak" "?show=everything"; do
 for vp in 375x812 768x1024 1440x900; do
  for scheme in light dark; do
   ./one.sh "$mode" $vp $scheme >> all.txt 2>&1
  done
 done
done
echo DONE >> all.txt
