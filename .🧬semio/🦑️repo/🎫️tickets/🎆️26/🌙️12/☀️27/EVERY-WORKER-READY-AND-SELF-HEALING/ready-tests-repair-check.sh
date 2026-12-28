#!/usr/bin/env bash
# On the present live program code: the repaired failure-log test; then tests and types of torn-snapshot-library-stage and the test of promotion-reason-stage. Exit 0 only when all pass.
export SEMIO_REPO_SELF_REINSTALL=off NO_COLOR=1; cd /Users/ueli/Documents/semio || exit 100
S="$HOME/.local/share/semio"; R='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready'
nice -n 15 repo stage test "$S/promotion-reason-stage" --language en -- '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🩺️cause/🧪️tests/🟦️.ts'; d=$?; echo "== promotion reason tests exit $d"
nice -n 15 repo stage test "$S/ready-tests-repair-stage" --language en -- "$R/🧪️tests/🧷️failure-log/🟦️.ts"; a=$?; echo "== live code exit $a"
nice -n 15 repo stage test "$S/torn-snapshot-library-stage" --language en -- "$R/🪂️sealed-fallback/🧪️tests/🟦️.ts"; b=$?; echo "== torn library tests exit $b"
nice -n 15 repo stage typecheck "$S/torn-snapshot-library-stage" --language en -- "$R/🪂️sealed-fallback/🟦️.ts" "$R/🪂️sealed-fallback/🧪️tests/🟦️.ts"; c=$?; echo "== torn library types exit $c"
L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library'
nice -n 15 repo stage typecheck "$S/jsx-declaration-stage" --language en -- "$L/🏗️build/📥️source/🔏️closure/🟢️node/🟨️jsx.d.mts" "$L/🏗️build/📥️source/🔏️closure/🟢️node/🔬️strict-parse/🟦️.ts" "$L/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts"; e=$?; echo "== jsx declaration types exit $e"
[ $e -eq 0 ] && [ $a -eq 0 ] && [ $b -eq 0 ] && [ $c -eq 0 ] && [ $d -eq 0 ]
