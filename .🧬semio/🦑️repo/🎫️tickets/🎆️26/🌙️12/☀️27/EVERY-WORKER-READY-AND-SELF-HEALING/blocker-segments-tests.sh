#!/usr/bin/env bash
# Tests and types of blocker-segments-stage.
export SEMIO_REPO_SELF_REINSTALL=off NO_COLOR=1; cd /Users/ueli/Documents/semio || exit 100
S="$HOME/.local/share/semio/blocker-segments-stage"; K='🧰️framework/🛍️products/🦑️repo/🔨️modules'; B="$K/🚧️blockers"; R="$K/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/📣️blocker-report/🧪️tests/🟦️.test.ts"
nice -n 15 repo stage test "$S" --language en -- "$B/🧪️tests/🧱️segments/🟦️.test.ts" "$B/🧪️tests/🔬️unit/🟦️.test.ts" "$B/🧪️tests/✂️text/🟦️.test.ts" "$R"; a=$?; echo "== tests exit $a"
nice -n 15 repo stage typecheck "$S" --language en -- "$B/🟦️.ts" "$B/🗄️store/🟦️.ts" "$B/🛡️replay/🟦️.ts" "$B/🧪️tests/🧱️segments/🟦️.test.ts" "$B/🧪️tests/🔬️unit/🟦️.test.ts" "$B/🧪️tests/✂️text/🟦️.test.ts" "$R"; b=$?; echo "== types exit $b"
[ $a -eq 0 ] && [ $b -eq 0 ]
