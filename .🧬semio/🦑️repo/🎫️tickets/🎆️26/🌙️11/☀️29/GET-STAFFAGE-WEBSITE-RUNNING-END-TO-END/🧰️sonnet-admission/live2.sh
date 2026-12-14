#!/bin/sh
B=/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
L=/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build
echo "### live never-settles"
"$B" test "$L/📸️snapshot/🧪️tests/🟦️.ts" -t "never settles" 2>&1 | grep -E "^\(fail\)|^ *[0-9]+ (pass|fail)|^error" | cut -c1-200
echo "### live advance digest"
"$B" test "$L/📸️snapshot/⏩️advance/🧪️tests/🟦️.ts" -t "journal-backed default and explicit digest" 2>&1 | grep -E "^\(fail\)|^ *[0-9]+ (pass|fail)|^error" | cut -c1-400
echo "### HEAD has test?"
grep -c "journal-backed default and explicit digest" /private/tmp/claude-501/s/786212554143/scratchpad/head/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/⏩️advance/🧪️tests/🟦️.ts
