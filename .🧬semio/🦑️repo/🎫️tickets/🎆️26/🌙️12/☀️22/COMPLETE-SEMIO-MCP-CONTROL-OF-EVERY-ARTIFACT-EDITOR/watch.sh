#!/bin/bash
# 👀️ Waits until a round's log holds more than n broken crates or the part ends, then prints the errors: bash watch.sh <round> <part> [broken] [tens of seconds]
cd /Users/ueli/Documents/semio || exit 1
T="$(dirname "$0")"; S="$T/🗑️generated/shared"; L="$S/round-$1-$2.log"; [ -f "$L" ] || L="$S/native-$1-$2.log"
for i in $(seq 1 "${4:-57}"); do
  [ -f "$S/round-$1-$2.txt" ] && break
  [ "$(grep -c 'could not compile' "$L" 2>/dev/null)" -gt "${3:-3}" ] && break
  sleep 10
done
date; ls "$S/round-$1-$2.txt" 2>/dev/null | wc -l; grep -c "Checking\|Compiling" "$L"
python3 "$T/errors.py" "$L" | grep "^error\|\^\^\^\|-->" | sed 's#/Users/ueli/Documents/semio/##; s#.cache/native-mcp/src/##; s#🧰️framework/🛍️products/💻️os/🔨️modules#OS#' | cut -c1-230 | head -90
tail -1 "$L" | cut -c1-160
