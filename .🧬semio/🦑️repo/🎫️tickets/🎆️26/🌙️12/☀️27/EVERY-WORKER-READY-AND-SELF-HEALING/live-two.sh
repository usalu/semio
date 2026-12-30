#!/bin/zsh
# Three test files on live text in one step: the concurrent build (does its reader miss the start limit there too?) and the role-scope tests g1-m18 changed on 29 December, 06:48.
export SEMIO_REPO_SELF_REINSTALL=off SEMIO_TEST_FILE_OFFLOAD=never SEMIO_REPO_CHANGES=off
T="${0:A:h}"; cd /Users/ueli/Documents/semio || exit 2
L="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"; F=("$L/⚡️caching/🚀️bootstrap/📦️dependencies/🚦️concurrent/🧪️tests/🟦️.ts" "$L/🏗️build/🧰️tool-setup/🎯️role-scope/🧪️tests/lane-demand.test.ts" "$L/🏗️build/🧰️tool-setup/🎯️role-scope/🧪️tests/🟦️.ts")
python3 -I "$T/banned-check.py" $F || exit 75
timeout --signal=TERM 2580 nice -n 15 repo test-file $F --language en; a=$?; echo "three live files exit $a"; exit $a
