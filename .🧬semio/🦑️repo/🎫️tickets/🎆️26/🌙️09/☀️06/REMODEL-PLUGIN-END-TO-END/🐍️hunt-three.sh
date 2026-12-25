#!/bin/sh
# 🩺️ Hunts the import hang with three browsers on the readable site build; ends all three at the first hang. Usage: sh <this file>
ticket="$(cd "$(dirname "$0")" && pwd)"; out="$ticket/🗑️generated"
bun=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
"$bun" "$ticket/📜️pages-server.mjs" "$out/site-debug" 60356 > /dev/null 2>&1 & server=$!
trap 'kill $server $one $two $three 2>/dev/null' EXIT
sleep 1
run() { "$bun" "$ticket/🧪️remodel-live-journey/🩺️stall-hunt.mjs" --url http://127.0.0.1:60356/ --out "$out/hunt-e$1" --rounds 15 --toggle > "$out/hunt-e$1.log" 2>&1; }
run 1 & one=$!; run 2 & two=$!; run 3 & three=$!
while kill -0 $one 2>/dev/null || kill -0 $two 2>/dev/null || kill -0 $three 2>/dev/null; do ls "$out"/hunt-e?/stacks.log > /dev/null 2>&1 && break; sleep 2; done
