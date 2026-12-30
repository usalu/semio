#!/bin/sh
export SEMIO_LAND_RUST_REMOTE=never
export SEMIO_LAND_REMOTE=never
# The two test files that were red in the first run of the joined gate 41, on the final text.
cd /Users/ueli/Documents/semio || exit 2
export SEMIO_REPO_SELF_REINSTALL=off SEMIO_TEST_FILE_OFFLOAD=never
python3 -I "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/EVERY-WORKER-READY-AND-SELF-HEALING/gate-41-sum.py"
nice -n 15 repo stage test "$HOME/.local/share/semio/mesh-41-CHECK-ONLY-stage" --language en -- "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🛰️ensure/🧪️tests/🟦️.ts" "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🧪️tests/📦️installed-form.test.ts"; a=$?
echo "gate 41 two exit $a"; exit $a
