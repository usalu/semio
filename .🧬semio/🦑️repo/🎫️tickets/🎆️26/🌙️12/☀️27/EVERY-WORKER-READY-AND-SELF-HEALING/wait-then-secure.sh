#!/bin/sh
# ⏳️ wait-then-secure.sh <pid of set-aside-list.py> <judged.json> <out.tsv>: waits for the list, then secures Mac after Mac and judges
while kill -0 "$1" 2>/dev/null; do sleep 10; done
grep -q "^END" set-aside-list-2027-01-01.log || { echo "the list did not reach its end"; exit 4; }
python3 -u set-aside-secure.py "$2" --all --one || exit 5
python3 -u set-aside-judge.py "$2" "$3" --all && echo "ALL DONE"
