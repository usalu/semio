#!/bin/sh
# 🤫️ Lays one left-behind stage anew every three minutes until its files have been quiet for ten minutes, then prints the sum and the dry check. Usage, from the checkout root: sh when-quiet.sh <stage> <g1-mNN> <title> <file or folder>...
D=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️31/LIVE-IS-WHOLE"; F=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS"; n="$1"; i=0
while [ $i -lt 40 ]; do i=$((i+1)); o="$(python3 -I "$D/whole-new-files-stage.py" "$@" 2>&1)"
 case "$o" in *"stands on live"*) printf '%s\n' "$n: $o"; exit 0;; *"MINUTES: none"*) break;; esac; sleep 75; done
date +%T; printf '%s\n' "$o" | grep -v "^   "; python3 -I "$F/stage-sum.py" "$n-stage"; nice python3 -I "$F/land-dry.py" "$n-stage" 2>&1 | grep -E "STOP|BREAKS|nowhere|would break|OWN TEXT|rust names|RECEIV"
