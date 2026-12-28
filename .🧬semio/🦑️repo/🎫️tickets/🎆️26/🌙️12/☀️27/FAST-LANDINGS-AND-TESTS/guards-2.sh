#!/bin/sh
# The real files of machine-guard-2-stage through repo stage test, one step, then the type check. Start only in a hub slot.
cd /Users/ueli/Documents/semio || exit 1
export SEMIO_REPO_SELF_REINSTALL=off NO_COLOR=1 SEMIO_REAL_LAUNCHD_TESTS=0; unset SEMIO_CAS_ROOT
repo stage test "$HOME/.local/share/semio/machine-guard-2-stage" --language=en -- '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🧪️tests/🧯️machine-commands/🟦️.test.ts' '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🧪️tests/🚧️live-state/🟦️.test.ts' '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🧪️tests/🏘️home-roots/🟦️.test.ts' '🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗺️topology/🧪️tests/🟦️.ts' '🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗺️topology/🥾️provision/🧪️tests/🟦️.ts' '🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🧪️tests/🛡️system-packages/🟦️.ts' '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔭️witness/🧪️tests/🟦️.ts' '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🧪️tests/🟦️.ts' '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/💾️storage/🧪️tests/📒️ledger/🟦️.ts' '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧪️tests/🟦️.ts'
echo "test exit $? $(date +%H:%M:%S)"
repo stage typecheck "$HOME/.local/share/semio/machine-guard-2-stage" --language=en
echo "typecheck exit $? $(date +%H:%M:%S)"
