#!/bin/sh
# 👀️ Follows a build round until it ends or has <n> broken crates: sh follow.sh <round> <part> [n] [tens of seconds]
cd /Users/ueli/Documents/semio || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE-SEMIO-MCP-CONTROL-OF-EVERY-ARTIFACT-EDITOR"; S="$T/🗑️generated/shared"; L="$S/round-$1-$2.log"; i=0
while [ $i -lt ${4:-54} ]; do
  [ -s "$S/round-$1-$2.txt" ] && break
  n="$(grep -ac 'could not compile' "$L" 2>/dev/null)"; [ "${n:-0}" -ge "${3:-3}" ] && break
  i=$((i + 1)); sleep 10
done
python3 "$T/errors.py" "$L" | grep -v '^ *|\|^ *=\|^$' | sed 's#/Users/ueli/Documents/semio/##' | cut -c1-240 | head -90
echo "checked $(grep -ac ' Checking ' "$L"), ended: $(head -1 "$S/round-$1-$2.txt" 2>/dev/null)"; tail -1 "$L" | cut -c1-140; date
