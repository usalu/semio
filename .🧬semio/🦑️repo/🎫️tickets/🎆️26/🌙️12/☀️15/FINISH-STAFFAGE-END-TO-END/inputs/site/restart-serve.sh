#!/bin/bash
# Restart the local release server on 127.0.0.1:6072
pkill -f "FINISH-STAFFAGE-END-TO-END/serve.mjs"
cd /Users/ueli/Documents/semio
BUN=~/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️15/FINISH-STAFFAGE-END-TO-END"
nohup $BUN "$PWD/$T/serve.mjs" "$PWD/🎓️teaching/🏛️architecture/🧍️staffage/🌐️site/📦️packages/🟦️typescript/dist/release" 6072 > "$PWD/$T/🗑️generated/site/serve.log" 2>&1 &
