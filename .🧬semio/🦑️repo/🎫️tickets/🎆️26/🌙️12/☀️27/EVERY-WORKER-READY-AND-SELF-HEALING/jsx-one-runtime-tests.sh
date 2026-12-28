#!/usr/bin/env bash
# Runs every test file of the stage in one `repo stage test`, so the overlay is prepared once; the exit code is that of the run.
set -uo pipefail
export SEMIO_REPO_SELF_REINSTALL=off
S="$HOME/.local/share/semio/jsx-one-runtime-stage"
C='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure'
cd /Users/ueli/Documents/semio || exit 100
nice -n 15 repo stage test "$S" --language en -- \
 "$C/🍞️bun/🧪️tests/captured-owned-import.test.ts" \
 "$C/🟢️node/🔬️strict-parse/🧪️tests/🟦️.ts" \
 "$C/🟢️node/🧪️tests/🟦️.ts" \
 "$C/🧪️tests/🧠️module-meta/🟦️.ts"
