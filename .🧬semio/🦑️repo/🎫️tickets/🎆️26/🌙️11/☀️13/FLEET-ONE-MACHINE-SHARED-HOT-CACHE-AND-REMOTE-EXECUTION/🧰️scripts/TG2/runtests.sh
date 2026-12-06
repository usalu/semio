#!/bin/zsh
# usage: runtests.sh LOGDIR ; runs the touched tests of TG2 one by one in the overlay
OV=$HOME/.l-H403/o/3f08/TG2
L="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land"
cd $OV || exit 1
export BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 SEMIO_TEST_PYTHON_BINARY=/Users/ueli/Documents/semio/.cache/b/t/m/python/interpreters/cpython-3.14.4-macos-aarch64-none/bin/python3.14
for f in "$L/📒️baseline/🧪️tests/🛟️unverified/🟦️.ts" "$L/📒️baseline/🧪️tests/🟦️.ts" "$L/📒️baseline/🧪️tests/🔬️typecheck/🟦️.ts" "$L/📒️baseline/🧪️tests/🩹️retry/🟦️.ts" "$L/📒️baseline/🧪️tests/⏱️load-timeout/🟦️.ts" "$L/🧪️tests/🚫️unanswered-test-file/🟦️.ts"; do
  n=$(echo "$f" | /usr/bin/sed 's/.*tests\///;s/\/[^\/]*$//;s/[^A-Za-z]//g')
  echo "== $f" >> $1/tests.log
  nice -n 15 bun test --timeout 120000 "./$f" >> $1/tests.log 2>&1
  echo "rc=$?" >> $1/tests.log
done
echo ALLDONE >> $1/tests.log
