#!/bin/sh
# 🕰️ walk-then-old-first.sh <pid of the walk>: when the list of g1-m08 is whole, compares and secures, files written before the reset of 28 December first
while kill -0 "$1" 2>/dev/null; do sleep 15; done
grep -q " END " own-files-g1-m08-2027-01-01.log || { echo "the walk did not reach its end"; exit 4; }
exec nice -n 15 python3 -u own-files-compare.py g1-m08 10 01.11.2026 --load=4 "--old=28.12.2026 00:34" --secure
