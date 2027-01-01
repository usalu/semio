#!/bin/sh
# ⏳️ wait-then-compare.sh <pid of the walk> <g1-m11> <free GiB> <since>: waits for the walk to end, then compares and secures
while kill -0 "$1" 2>/dev/null; do sleep 10; done
grep -q " END " "own-files-$2-2027-01-01.log" || { echo "the walk did not reach its end"; exit 4; }
exec python3 -u own-files-compare.py "$2" "$3" "$4" --secure
