#!/bin/zsh
OV=$HOME/.l-H403/o/3f08/TG2
L="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land"
cd $OV || exit 1
export BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 SEMIO_TEST_PYTHON_BINARY=/Users/ueli/Documents/semio/.cache/b/t/m/python/interpreters/cpython-3.14.4-macos-aarch64-none/bin/python3.14
for f in "$L/🧪️tests/🟦️.ts" "$L/🧪️tests/⏳️capacity-not-run/🟦️.ts" "$L/🎭️stage-run/🧪️tests/🟦️.ts"; do
  [ -e "$f" ] || continue
  echo "== $f" >> $1/tests2.log
  nice -n 15 bun test --timeout 120000 "./$f" >> $1/tests2.log 2>&1
  echo "rc=$?" >> $1/tests2.log
done
echo ALLDONE >> $1/tests2.log
