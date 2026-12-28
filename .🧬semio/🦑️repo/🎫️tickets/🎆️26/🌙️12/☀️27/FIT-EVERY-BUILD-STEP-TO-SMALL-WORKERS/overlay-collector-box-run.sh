cd "$HOME/../mirror" || exit 9
L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build'
for f in "$L/🧹️cache-gc/🪣️stage-sweep/🧪️tests/🟦️.ts" "$L/🧹️cache-gc/🛌️idle/🧪️tests/🟦️.ts" "$L/📸️snapshot/🧪️tests/🧹️orphans/🟦️.ts" "$L/📸️snapshot/🧪️tests/🏠️host-pressure/🏠️stages.test.ts"; do echo "=== $f"; "$1" test --timeout 60000 "./$f" 2>&1; echo "exit $?"; done
