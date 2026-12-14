#!/bin/sh
B=/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
L=/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build
"$B" test "$L/🌡️host-capacity/🧹️disk-recovery/🧪️tests/🟦️.ts" 2>&1 | grep -B2 -A22 "^error:" | head -120
echo ======
"$B" test "$L/📸️snapshot/🧊️frozen/🧪️tests/🟦️.ts" 2>&1 | grep -B2 -A22 "^error:" | head -120
