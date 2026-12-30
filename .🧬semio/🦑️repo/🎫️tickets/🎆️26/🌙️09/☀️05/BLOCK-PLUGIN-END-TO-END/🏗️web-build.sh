#!/usr/bin/env bash
# 🌐️ Type-checks the frozen copy and, when only the four known errors remain, builds the named test site: web-build.sh <site script>.
T=$(cd "$(dirname "$0")" && pwd); V=/private/tmp/claude-501/s/068211072079/scratchpad/evidence-f; cd /Users/ueli/Documents/semio
python3 -u "$T/🏗️run-granted.py" 2300 -- "$T/🏗️type-check-f.sh" >/dev/null 2>&1
n=$(grep -c 'error TS' $V/tsc-frozen.log); o=$(grep 'error TS' $V/tsc-frozen.log | grep -vc wasm-bindings); echo "$(date +%T) tsc errors $n, new $o"
grep 'error TS' $V/tsc-frozen.log | grep -v wasm-bindings | sed 's/.*🔨️modules\///' | cut -c1-500
[ "$o" = 0 ] && [ "$n" = 4 ] || exit 2
python3 -u "$T/🏗️run-granted.py" 2300 -- "$T/$1" 2>&1 | grep -v '^\[capacity\]\|^Run\|repo\]\|position\|\[scheduler\]'
