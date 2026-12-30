#!/bin/bash
# ⛓️ chain.sh <list>: runs the lines of a list one after the other (one heavy command at a time), each `sheet …` or `check …` with the arguments of sheet.sh / check.sh; logs to 🗑️generated/m06/chain.log.
D="$(cd "$(dirname "$0")" && pwd)"; G="$D/../../🗑️generated/m06"
while read -r kind rest; do
  [ -z "$kind" ] && continue
  echo "== $(date +%H:%M:%S) $kind $rest" >> "$G/chain.log"
  # shellcheck disable=SC2086
  "$D/$kind.sh" $rest >> "$G/chain.log" 2>&1
done < "$1"
echo "== $(date +%H:%M:%S) done $1" >> "$G/chain.log"
