#!/bin/sh
cd "$(git rev-parse --show-toplevel)" || exit 1
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/🗑️generated"
LOG="$1"; shift
n=0
while :; do
  repo cargo --store=shared --configuration=prototype --parallelism=3 -- "$@" > "$G/$LOG" 2>&1
  rc=$?
  { [ "$rc" = 3 ] || [ "$rc" = 137 ] || [ "$rc" = 143 ] || grep -q 'source identity changed' "$G/$LOG"; } && [ "$n" -lt 30 ] && { n=$((n+1)); continue; }
  echo "exit $rc" >> "$G/$LOG"
  exit $rc
done
