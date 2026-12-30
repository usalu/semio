#!/bin/sh
# Round 7: the journeys in the coordinator's order, each group under its own grant, verdicts copied to 🗑️generated/journeys/r7-<name>-<n>.json.
# Usage (from the repository root): SOURCING_URL=… sh <this file>
ticket=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/SOURCING-TYPOLOGY-PRODUCTION"
out="$ticket/🗑️generated/journeys"
run() {
  name="$1"
  n="$2"
  steps="$3"
  rm -f "$out/$name/$name.json"
  STEPS="$steps" sh "$ticket/journeys/groups-dec28.sh" "r7-$name-$n.txt" "$name"
  [ -f "$out/$name/$name.json" ] && cp "$out/$name/$name.json" "$out/r7-$name-$n.json"
  echo "$(date +%H:%M:%S) done $name $n" >> "$out/r7-progress.txt"
}
unset STEPS
run history 1 ""
for n in 2 3 4 5; do run history "$n" "history edit"; done
for n in 1 2 3; do run selection "$n" ""; done
run surfaces 1 ""
run controls 1 ""
run controls 2 ""
for name in representations journey typologies images unknown persistence transfer editing switching; do run "$name" 1 ""; done
