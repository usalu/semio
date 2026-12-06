#!/bin/sh
cd "$(git rev-parse --show-toplevel)" || exit 1
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/🗑️generated"
name="$1"; N="$2"; shift 2
while :; do
  repo cargo --store=shared --configuration=prototype -- "$@" > "$G/$name-$N.log" 2>&1
  rc=$?; echo "exit $rc" >> "$G/$name-$N.log"
  grep -q 'source identity changed' "$G/$name-$N.log" || exit $rc
done
