#!/bin/sh
cd /Users/ueli/Documents/semio || exit 2
B=/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
L=/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library
S=$L/🏗️build/📸️snapshot
status=0
for f in \
 "$L/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧪️tests/🧭️closure-law/🟦️.ts" "$L/🏗️build/⌨️command/🧭️selection/🧪️tests/🟦️.ts" "$L/🏗️build/🏛️sealed/🧪️tests/🧲️installed-drift-retry/🟦️.ts" "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🖊️dwg/📦️packages/🦀️rust/🧪️script/🟦️.ts" \
 "$L/🏗️build/🏛️sealed/🧪️tests/🚦️trampoline/🟦️.ts" \
 "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️whole/🧪️tests/🟦️.ts" \
 "$L/🏗️build/🌡️host-capacity/🧹️disk-recovery/🧪️tests/🟦️.ts" \
 "$S/🧪️tests/🔒️lane-in-use/🟦️.ts" "$S/🧪️tests/🪞️overlay-direct/🟦️.ts" "$S/🧪️tests/🟦️.ts" \
 "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🏠️short-base/🧪️tests/🟦️.ts" \
 "$S/⏩️advance/🧪️tests/🟦️.ts" "$S/🧊️frozen/🧪️tests/🟦️.ts" "$S/🔁️reuse/🧪️tests/🟦️.ts" "$S/🥂️bless/🧪️tests/🟦️.ts" "$S/📈️progress/🧪️tests/🟦️.ts"; do
 echo "### $f"
 "$B" test "$f" 2>&1 | grep -E "^\(fail\)|^ *[0-9]+ (pass|fail)|^error:" | cut -c1-300
 [ "${PIPESTATUS:-0}" ] 
done
