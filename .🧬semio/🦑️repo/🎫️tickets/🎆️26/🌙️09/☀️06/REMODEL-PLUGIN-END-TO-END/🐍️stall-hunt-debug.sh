#!/bin/sh
ticket="$(cd "$(dirname "$0")" && pwd)"
bun=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
"$bun" "$ticket/📜️pages-server.mjs" "$ticket/🗑️generated/site-debug" 60355 > /dev/null 2>&1 & server=$!
trap 'kill $server' EXIT
sleep 1
"$bun" "$ticket/🧪️remodel-live-journey/🩺️stall-hunt.mjs" --url http://127.0.0.1:60355/ --out "$ticket/🗑️generated/hunt-a" --rounds "${1:-12}" --toggle > "$ticket/🗑️generated/hunt-a.log" 2>&1 & a=$!
"$bun" "$ticket/🧪️remodel-live-journey/🩺️stall-hunt.mjs" --url http://127.0.0.1:60355/ --out "$ticket/🗑️generated/hunt-b" --rounds "${1:-12}" --toggle > "$ticket/🗑️generated/hunt-b.log" 2>&1 & b=$!
wait $a; wait $b
cat "$ticket/🗑️generated/hunt-a.log"; echo ---; cat "$ticket/🗑️generated/hunt-b.log"
