#!/bin/bash
# usage: vtr.sh <out> <filters...>  runs the course react suite with retries on SIGTERM (143)
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️23/ARCHITECTURE-COURSE-REDEPLOY-READINESS"
R=/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🎯️targets/⚛️react/📦️packages/🟦️typescript
out=$1; shift
for i in 1 2 3 4; do sh "$T/scripts/gate/vt.sh" "$R" ../../🧪️tests/🎚️config/🟦️.ts "$@" > "$out" 2>&1; c=$?; [ $c -ne 143 ] && break; done
grep -E "^ FAIL|Tests |Test Files" "$out" | cut -c1-300
