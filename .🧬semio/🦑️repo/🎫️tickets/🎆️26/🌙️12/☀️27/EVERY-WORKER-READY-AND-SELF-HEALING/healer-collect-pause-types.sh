#!/bin/sh
export SEMIO_REPO_CHANGES=off
export SEMIO_LAND_RUST_REMOTE=never
export SEMIO_LAND_REMOTE=never
# The types of the healer tests and declarations with healer-collect-pause-stage.
cd /Users/ueli/Documents/semio || exit 2
export SEMIO_REPO_SELF_REINSTALL=off
H="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer"
timeout --signal=TERM 2400 python3 -I "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/EVERY-WORKER-READY-AND-SELF-HEALING/overlay-holds-stage.py" "healer-collect-pause-stage" nice -n 15 repo stage typecheck "$HOME/.local/share/semio/healer-collect-pause-stage" --language en -- "$H/🧪️tests/🟦️.ts" "$H/🟨️.d.mts"; a=$?
echo "healer-collect-pause typecheck exit $a"; exit $a
