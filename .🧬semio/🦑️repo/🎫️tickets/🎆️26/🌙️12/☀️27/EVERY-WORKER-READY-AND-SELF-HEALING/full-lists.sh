#!/bin/sh
# 📚️ full-lists.sh: the full lists of the Macs with an open reset, and of g1-m10, m21 and m15 (by word of 1 January about 08:57 asked below a load of 6 a core), in turns: names first, then the contents of files written before the reset, then the rest. A Mac without a calm moment for 20 minutes gives its turn to the next; every step resumes where it stopped. Ends when all are compared or after 60 rounds
turn() { m=$1; free=$2; old=$3; extra=$4; w="own-files-$m-2027-01-01.log"; c="own-files-$m-compare-2027-01-01.log"; touch "$w" "$c"
  grep -q " END " "$c" && return 0
  if ! grep -q " END " "$w"; then nice -n 10 python3 -u own-files-walk.py "$m" "$free" --dirs=200 --pause=10 --wait=20 $extra >> "$w" 2>&1; echo "$(date +%T) $m list: $(tail -1 "$w")"; fi
  grep -q " END " "$w" || return 1
  nice -n 10 python3 -u own-files-compare.py "$m" "$free" 01.11.2026 ${old:+"--old=$old"} --secure --wait=20 $extra >> "$c" 2>&1; echo "$(date +%T) $m compare: $(tail -1 "$c")"
  grep -q " END " "$c"; }
i=0
while [ $i -lt 60 ]; do i=$((i+1)); left=0
  turn g1-m21 10 "" "--load=60" || left=1
  turn g1-m15 6 "" "--load=60" || left=1
  turn g1-m22 10 "29.12.2026 02:30" "" || left=1
  turn g1-m10 10 "" "" || left=1
  turn g1-m02 5 "24.12.2026 10:05" "" || left=1
  turn g1-m08 10 "28.12.2026 00:34" "--load=4" || left=1
  [ $left = 0 ] && { echo "ALL LISTS DONE"; exit 0; }
  sleep 30
done
echo "ENDED WITH LISTS OPEN"
