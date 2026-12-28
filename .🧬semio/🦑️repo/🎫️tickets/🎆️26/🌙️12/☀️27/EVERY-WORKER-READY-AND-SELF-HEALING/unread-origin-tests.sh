#!/usr/bin/env bash
# Tests and types of unread-origin-stage.
export SEMIO_REPO_SELF_REINSTALL=off NO_COLOR=1; cd /Users/ueli/Documents/semio || exit 100
S="$HOME/.local/share/semio/unread-origin-stage"; D="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test"
T=("$D/🧪️tests/🟦️.ts" "$D/🧭️replica/🧪️tests/live-cut.test.ts" "$D/🛫️flight/🧪️tests/🟦️.ts"); for f in "$D/🧭️replica/🪜️lag/🧪️tests"/*.ts; do [ -f "$f" ] && T+=("$f"); done
nice -n 15 repo stage test "$S" --language en -- "${T[@]}"; a=$?; echo "== unread origin tests exit $a $(date +%T)"
nice -n 15 repo stage typecheck "$S" --language en -- "$D/📐️policy/🟦️.ts"; b=$?; echo "== unread origin types exit $b $(date +%T)"
[ $a -eq 0 ] && [ $b -eq 0 ]
