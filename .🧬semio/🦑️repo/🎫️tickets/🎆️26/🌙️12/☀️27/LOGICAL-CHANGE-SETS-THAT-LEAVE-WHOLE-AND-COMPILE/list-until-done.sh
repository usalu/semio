#!/bin/sh
# usage: list-until-done.sh <m03> <hours>; the gentle listing by day, tried again every 5 minutes after each stop (round over 180 s, guard not calm, machine silent), until it is whole or the hours are over. The folders already listed are kept.
C="$(cd "$(dirname "$0")" && pwd)" || exit 9; e=$(( $(date +%s) + $2 * 3600 ))
while [ "$(date +%s)" -lt $e ]; do
  python3 -B -I "$C/full-listing.py" "$1" 3 --day; r=$?
  [ $r -eq 0 ] && exit 0
  [ $r -eq 1 ] && exit 1
  sleep 300
done
echo "not whole after $2 hours"; exit 4
