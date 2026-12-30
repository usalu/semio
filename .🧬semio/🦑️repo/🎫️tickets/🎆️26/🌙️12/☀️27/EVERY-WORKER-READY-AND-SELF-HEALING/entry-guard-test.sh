#!/bin/zsh
# test-copies-leave-entry-alone-stage on the hub: the guard's own two tests, the fence's live-state test, then the readiness ports' neighbours that start a loop.
export SEMIO_REPO_SELF_REINSTALL=off SEMIO_LAND_REMOTE=never SEMIO_LAND_RUST_REMOTE=never SEMIO_TEST_FILE_OFFLOAD=never SEMIO_REPO_CHANGES=off
T="${0:A:h}"; cd /Users/ueli/Documents/semio || exit 2
S=test-copies-leave-entry-alone-stage; L="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"; R="$L/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready"
F=("$R/🏠️own-worktree/🧪️tests/🚪️behaviour.test.ts" "$R/🏠️own-worktree/🧪️tests/🟦️.test.ts" "$R/🏠️own-worktree/🧪️tests/🚀️plain-start.test.ts" "$L/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🧪️tests/🚧️live-state/🟦️.test.ts" "$R/🧪️tests/🟦️.ts")
python3 -I "$T/banned-check.py" $F || exit 75
timeout --signal=TERM 2580 python3 -I "$T/overlay-holds-stage.py" $S nice -n 15 repo stage test "$HOME/.local/share/semio/$S" --language en -- $F; a=$?
echo "entry guard exit $a"; exit $a
