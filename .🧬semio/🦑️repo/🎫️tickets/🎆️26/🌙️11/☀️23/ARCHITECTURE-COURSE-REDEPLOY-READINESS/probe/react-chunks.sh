#!/bin/bash
# usage: react-chunks.sh — runs the course React tests in chunks of 12 folders and prints the failures per chunk.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️23/ARCHITECTURE-COURSE-REDEPLOY-READINESS"
P="/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course"
O="$T/🗑️generated/final"; mkdir -p "$O"
ls "$P/🧪️tests" | grep -v '\.' | split -l 12 - "$O/chunk-"
for c in "$O"/chunk-*; do
  timeout 900 sh "$T/scripts/gate/vt.sh" "$P/🎯️targets/⚛️react" 🧪️tests/🎚️config/🟦️.ts $(cat "$c") > "$c.log" 2>&1
  echo "== $(basename $c): $(grep -E '^ +Tests ' "$c.log" | tail -1)"; grep -E '^ +(FAIL|×)' "$c.log" | head -20
done
