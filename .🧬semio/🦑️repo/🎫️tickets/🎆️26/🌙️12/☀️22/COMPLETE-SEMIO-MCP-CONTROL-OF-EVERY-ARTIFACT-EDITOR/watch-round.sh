#!/bin/sh
cd /Users/ueli/Documents/semio || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE-SEMIO-MCP-CONTROL-OF-EVERY-ARTIFACT-EDITOR/🗑️generated/shared"
n=$1
known=${2:-0}
last=0
still=0
while :; do
  errors=$(cat "$T"/check-"$n"-*.log 2>/dev/null | grep -E '^error' | grep -vc 'could not compile')
  crates=$(cat "$T"/check-"$n"-*.log 2>/dev/null | grep -cE 'Checking|Compiling')
  [ "$errors" -gt "$known" ] && { echo "new errors: $errors"; break; }
  grep -q "^round $n ended" "$T/rounds.txt" && { echo "round ended"; break; }
  [ "$crates" = "$last" ] && still=$((still + 1)) || still=0
  [ "$still" -ge 90 ] && { echo "no progress for 15 minutes"; break; }
  last=$crates
  sleep 10
done
date
echo "crates $crates"
tail -3 "$T/rounds.txt"
cat "$T"/check-"$n"-*.log | grep -A6 -E '^error' | cut -c1-240 | tail -80
