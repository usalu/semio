#!/bin/sh
# 🔁️ Repeats chosen groups of the live journey against a finished site folder, one browser at a time. Usage (repo root): sh <this file> <folder> <group:steps[:extra options]>…
export LC_ALL=en_US.UTF-8
ticket="$(cd "$(dirname "$0")" && pwd)"
bun=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
out="$ticket/🗑️generated/live-journey/site"; mkdir -p "$out"
folder="$1"; shift
"$bun" "$ticket/📜️pages-server.mjs" "$folder" 60355 >> "$out/server.log" 2>&1 &
server=$!
trap 'kill $server' EXIT
sleep 1
for row in "$@"; do
  name="${row%%:*}"; rest="${row#*:}"; steps="${rest%%:*}"; options=""; [ "$rest" = "$steps" ] || options="${rest#*:}"
  "$bun" "$ticket/🧪️remodel-live-journey/📜️journey.mjs" --url http://127.0.0.1:60355/ --keep-server --packed --steps "$steps" --out "$out/$name" $options > "$out/$name.log" 2>&1
  echo "== $name $(date +%T)"; grep -E '^(PASSED|FAILED|SKIPPED|DEFECT)' "$out/$name.log" | cut -c1-400
done
