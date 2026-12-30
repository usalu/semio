#!/bin/sh
# Round 9 (6406): the journeys in the coordinator's order, each group under its own grant, verdicts copied to 🗑️generated/journeys/r9-<name>-<n>.json.
# Usage (from the repository root): SOURCING_URL=… sh <this file>
ticket=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/SOURCING-TYPOLOGY-PRODUCTION"
out="$ticket/🗑️generated/journeys"
run() {
  name="$1"
  n="$2"
  steps="$3"
  rm -f "$out/$name/$name.json"
  STEPS="$steps" sh "$ticket/journeys/groups-dec28.sh" "r9-$name-$n.txt" "$name"
  [ -f "$out/$name/$name.json" ] && cp "$out/$name/$name.json" "$out/r9-$name-$n.json"
  echo "$(date +%H:%M:%S) done $name $n" >> "$out/r9-progress.txt"
}
unset STEPS
for n in 1 2 3; do run controls "$n" ""; done
run history 1 ""
for n in 2 3; do run history "$n" "history edit"; done
for name in surfaces journey selection editing switching typologies images unknown persistence transfer representations; do run "$name" 1 ""; done
