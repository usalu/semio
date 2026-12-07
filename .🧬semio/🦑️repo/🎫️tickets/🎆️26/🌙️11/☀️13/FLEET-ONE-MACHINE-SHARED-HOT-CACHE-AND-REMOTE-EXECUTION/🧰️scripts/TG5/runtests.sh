#!/bin/zsh
# usage: runtests.sh <log> <test file relative to the overlay>...; direct pinned bun in the TG5 overlay
OV=${OV:-/Users/ueli/.l-H403/o/3f08/TG5}; LOG=$1; shift
B=/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
export BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 SEMIO_TEST_PYTHON_BINARY=/Users/ueli/Documents/semio/.cache/b/t/m/python/interpreters/cpython-3.14.4-macos-aarch64-none/bin/python3.14
cd $OV || exit 9
for f in "$@"; do echo "== $f" >> $LOG; $B test --timeout 120000 "./$f" >> $LOG 2>&1; echo "rc=$?" >> $LOG; done
echo ALLDONE >> $LOG
