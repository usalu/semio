cd "$HOME/../mirror" || exit 9
case "$PWD" in "$HOME/Documents"*|*/Documents/semio*) exit 9;; esac
L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build'
for f in "$L/🧹️cache-gc/🧪️tests/🟦️.ts" "$L/🧹️cache-gc/🪣️stage-sweep/🧪️tests/🟦️.ts"; do echo "=== $f"; "$1" test --timeout 60000 "./$f" 2>&1; echo "exit $?"; done
