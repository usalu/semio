#!/bin/zsh
# typecheck of the two test repairs in one check-only stage, on the hub.
export SEMIO_REPO_SELF_REINSTALL=off SEMIO_LAND_REMOTE=never SEMIO_LAND_RUST_REMOTE=never SEMIO_REPO_CHANGES=off SEMIO_TEST_FILE_OFFLOAD=never
T="${0:A:h}"; exec > "$T/🗑️generated/two-repairs-typecheck.log" 2>&1; cd /Users/ueli/Documents/semio || exit 2
L="🧰️framework/🛍️products/🦑️repo/🔨️modules"; F=("$L/📚️library/🏗️build/📥️caller/🎯️static-dispatch/🧪️tests/🟦️.test.ts" "$L/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🚨️emergency/🧽️reclaim/🧪️tests/🟦️.ts")
python3 -I "$T/banned-check.py" $F || exit 75
timeout --signal=TERM 2580 python3 -I "$T/overlay-holds-stage.py" two-test-repairs-CHECK-stage nice -n 15 repo stage typecheck "$HOME/.local/share/semio/two-test-repairs-CHECK-stage" --language en -- $F; a=$?
echo "two repairs typecheck exit $a"; exit $a
