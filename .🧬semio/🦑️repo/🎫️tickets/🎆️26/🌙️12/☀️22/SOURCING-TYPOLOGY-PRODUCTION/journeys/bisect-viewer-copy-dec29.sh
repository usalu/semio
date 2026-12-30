#!/bin/sh
# Runs the surfaces journey with the viewer Copy step after growing sets of the viewer steps before it, to find the step that keeps the Editor button from switching back.
# Usage (from the repository root): SOURCING_URL=… sh <this file>
ticket=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/SOURCING-TYPOLOGY-PRODUCTION"
out="$ticket/🗑️generated/journeys"
A="switching Editor to Viewer and back"
for set in "A|viewer Copy" "A|viewer table is read-only|viewer Copy" "A|viewer Curated and Grid|viewer Copy" "A|viewer pool searches|viewer Copy" "A|viewer table sorts|viewer Copy"; do
  pattern=$(printf '%s' "$set" | sed "s/^A|/$A|/")
  STEPS="$pattern" LANGS=en sh "$ticket/journeys/groups-dec28.sh" bisect-copy.txt surfaces
  echo "== $pattern" >> "$out/bisect-copy-result.txt"
  grep "^PASS\|^FAIL" "$out/surfaces/log.txt" >> "$out/bisect-copy-result.txt"
done
