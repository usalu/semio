#!/bin/sh
B=/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
L=/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build
for f in "$L/⌨️command/🧭️selection/🧪️tests/🟦️.ts" "$L/🏛️sealed/🧪️tests/🚦️trampoline/🟦️.ts"; do "$B" test "$f" 2>&1 | grep -E "SyntaxError|^error|Cannot find|^ *[0-9]+ (pass|fail)" | cut -c1-300 | head -4; done
