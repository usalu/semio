#!/bin/sh
# 🗂️ sort-the-rest.sh <pid of the securing> <g1-m08>…: one job after the other at nice 19: waits for the securing, then sorts, narrows, checks the winner and writes the author's page for each Mac in the order given, then starts the comparison of g1-m11 again at its place (a stopped program does not stay stopped: the mesh service wakes it after 25 s). A Mac whose group D exists already is not sorted again. Rests while the file REST-NOW lies beside it.
E="$PWD"; J="$HOME/.local/share/semio/set-aside-since-2712.json"; S=$1; shift
while kill -0 "$S" 2>/dev/null; do sleep 15; done; echo "$(date +%T) securing ended"
for m in "$@"; do
  while [ -e REST-NOW ]; do sleep 30; done
  echo "$(date +%T) $m begins"
  { [ -s "$E/sorted-$m-D.tsv" ] && echo "$m is sorted already" || nice -n 19 python3 -u set-aside-sort.py "$J" "$E/sorted-$m" "$m"; } && nice -n 19 python3 -u set-aside-narrow.py "$E/sorted-$m-D.tsv" "$J" "$E/possibly-lost-$m.tsv" && nice -n 19 python3 -u pages-per-mac.py "possibly-lost-$m.tsv" "$J" own-versions-replaced "$m" && nice -n 19 python3 -u winner-poorer.py "possibly-lost-$m.tsv" "winner-poorer-$m.tsv" || { echo "$m FAILED, chain stopped"; exit 7; }
  echo "$(date +%T) $m DONE"
done
echo "ALL SORTED, $(date +%T) comparison of g1-m11 starts again"
exec nice -n 19 python3 -u own-files-compare.py g1-m11 10 15.12.2026 --secure >> own-files-g1-m11-compare-2027-01-01.log 2>&1
