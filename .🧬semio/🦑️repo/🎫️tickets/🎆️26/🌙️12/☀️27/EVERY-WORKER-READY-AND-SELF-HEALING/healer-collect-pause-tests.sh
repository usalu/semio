#!/bin/sh
export SEMIO_REPO_CHANGES=off
export SEMIO_LAND_RUST_REMOTE=never
export SEMIO_LAND_REMOTE=never
# The healer tests and those of the modules that import the healer, with healer-collect-pause-stage.
cd /Users/ueli/Documents/semio || exit 2
export SEMIO_REPO_SELF_REINSTALL=off SEMIO_TEST_FILE_OFFLOAD=never
S="$HOME/.local/share/semio/healer-collect-pause-stage"
H="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer"
set -- "$H/🧪️tests/🟦️.ts" "$H/🧪️tests/🧾️failure-text.test.ts" "$H/🔁️loop/🧪️tests/🟦️.ts" "$H/🪞️heads/🧪️tests/🟦️.ts" "$H/🧹️disk-sweep/🧪️tests/🟦️.ts" "$H/🩹️held-release/🧪️tests/🟦️.ts" "$H/🩹️held-release/🧪️tests/↩️restore.ts"
python3 -I "$(dirname "$0")/banned-check.py" "$@" || exit 75
timeout --signal=TERM 2400 python3 -I "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/EVERY-WORKER-READY-AND-SELF-HEALING/overlay-holds-stage.py" "healer-collect-pause-stage" nice -n 15 repo stage test "$S" --language en -- "$@"; a=$?
echo "healer-collect-pause tests exit $a"; exit $a
