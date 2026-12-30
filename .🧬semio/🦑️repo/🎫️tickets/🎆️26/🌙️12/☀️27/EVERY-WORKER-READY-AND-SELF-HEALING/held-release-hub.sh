#!/bin/sh
# The held-release test with healer-collect-pause-stage on the hub: its first green came from g1-m16 only.
export SEMIO_REPO_SELF_REINSTALL=off SEMIO_LAND_REMOTE=never SEMIO_LAND_RUST_REMOTE=never SEMIO_REPO_CHANGES=off
T="$(cd "$(dirname "$0")" && pwd)"; cd /Users/ueli/Documents/semio || exit 2
F="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/🩹️held-release/🧪️tests/🟦️.ts"
python3 -I "$T/banned-check.py" "$F" || exit 75
timeout --signal=TERM 2400 python3 -I "$T/overlay-holds-stage.py" healer-collect-pause-stage nice -n 15 repo stage test "$HOME/.local/share/semio/healer-collect-pause-stage" --language en -- "$F"; a=$?; echo "held-release hub exit $a"; exit $a
