#!/bin/sh
cd /Users/ueli/Documents/semio/🌎️hub || exit 1
G="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/🗑️generated"
while [ "$(repo capacity status 2>&1 | grep -c '^\[capacity\]   waiting')" -gt 1 ]; do sleep 60; done
repo capacity run --memory=2048 --cpu=2 -- repo cargo --store=shared --configuration=prototype -- test -p semio-hub-space-app > "$G/space-tests-2.log" 2>&1
repo capacity run --memory=2048 --cpu=2 -- repo cargo --store=shared --configuration=prototype -- test -p semio-hub-space-laws > "$G/space-tests-3.log" 2>&1
echo done > "$G/space-tests-done"
