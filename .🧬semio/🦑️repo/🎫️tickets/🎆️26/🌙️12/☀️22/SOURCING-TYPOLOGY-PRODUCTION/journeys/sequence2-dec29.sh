#!/bin/sh
# Round 8 (6405): the journeys in the coordinator's order, each group under its own grant, verdicts copied to 🗑️generated/journeys/r8-<name>-<n>.json.
# Usage (from the repository root): SOURCING_URL=… sh <this file>
ticket=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/SOURCING-TYPOLOGY-PRODUCTION"
out="$ticket/🗑️generated/journeys"
run() {
  name="$1"
  n="$2"
  steps="$3"
  rm -f "$out/$name/$name.json"
  STEPS="$steps" sh "$ticket/journeys/groups-dec28.sh" "r8-$name-$n.txt" "$name"
  [ -f "$out/$name/$name.json" ] && cp "$out/$name/$name.json" "$out/r8-$name-$n.json"
  echo "$(date +%H:%M:%S) done $name $n" >> "$out/r8-progress.txt"
}
unset STEPS
run history 1 ""
for n in 2 3 4 5; do run history "$n" "history edit"; done
for n in 1 2; do run selection "$n" ""; done
for name in typologies images unknown persistence transfer editing switching representations; do run "$name" 1 ""; done
