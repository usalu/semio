#!/bin/sh
# reports-do-not-wait-for-code-ts-stage: red on live text, then tests and type check of the stage. One hub step.
export SEMIO_REPO_SELF_REINSTALL=off SEMIO_REPO_CHANGES=off SEMIO_LAND_REMOTE=never SEMIO_TEST_FILE_OFFLOAD=never
cd /Users/ueli/Documents/semio || exit 2
S="$HOME/.local/share/semio/reports-do-not-wait-for-code-ts-stage"
RED="$HOME/.local/share/semio/scratch-late-reports-target/ts-red-stage"
M="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🛡️resilience/🧪️tests"
timeout -s TERM 600 nice -n 10 repo --language=en stage test "$RED" -- "$M/🧹️store-leftovers.test.ts"; echo "red (expected to fail) exit $?"
timeout -s TERM 900 nice -n 10 repo --language=en stage test "$S" -- "$M/🧹️store-leftovers.test.ts" "$M/🪧️code-use.test.ts" "$M/🟦️.ts"; a=$?; echo "green tests exit $a"
timeout -s TERM 900 nice -n 10 repo --language=en stage typecheck "$S"; b=$?; echo "typecheck exit $b"
