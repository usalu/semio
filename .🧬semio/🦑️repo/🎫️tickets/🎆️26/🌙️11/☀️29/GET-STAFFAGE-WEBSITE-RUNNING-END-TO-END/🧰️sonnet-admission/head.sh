#!/bin/sh
S=/private/tmp/claude-501/s/786212554143/scratchpad/head
B=/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
L=$S/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build
cd $S
for f in "$L/📸️snapshot/⏩️advance/🧪️tests/🟦️.ts" "$L/🌡️host-capacity/🧹️disk-recovery/🧪️tests/🟦️.ts" "$L/📸️snapshot/🧊️frozen/🧪️tests/🟦️.ts"; do
 echo "### HEAD $f" | sed "s|$L/||"
 "$B" test "$f" 2>&1 | grep -E "^\(fail\)|^ *[0-9]+ (pass|fail)|^error|SyntaxError" | cut -c1-260
done
echo "### HEAD never-settles"
"$B" test "$L/📸️snapshot/🧪️tests/🟦️.ts" -t "never settles" 2>&1 | grep -E "^\(fail\)|^ *[0-9]+ (pass|fail)|^error" | cut -c1-200
