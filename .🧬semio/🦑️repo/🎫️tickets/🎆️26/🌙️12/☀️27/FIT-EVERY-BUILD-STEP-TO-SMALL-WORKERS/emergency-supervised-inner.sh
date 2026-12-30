#!/bin/zsh
# 🏖️ The one supervised run, inside the sandbox: the refusals first, then the test file.
/bin/sh "$1/emergency-refusals.sh" "$2" "$3" || { echo "NOT STARTED: something is open"; exit 9; }
cd "$HOME/../mirror" || exit 9
M='🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🚨️emergency/🧪️tests/🟦️.ts'
SEMIO_TEST_FILE_SUPERVISED="$M: supervised run of lean-builds, allowed by the main session on 28 December 2026" "$2/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun" test --timeout 60000 "./$M" 2>&1; code=$?; echo "[check] emergency tests: exit $code"; exit $code
