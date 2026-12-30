#!/bin/sh
export SEMIO_REPO_CHANGES=off
export SEMIO_LAND_RUST_REMOTE=never
export SEMIO_LAND_REMOTE=never
# Tests of provisioning-folder-stays-stage: the clean-up of a full disk leaves the provisioning folder of the home folder alone. First with the stage, then the types.
cd /Users/ueli/Documents/semio || exit 2
export SEMIO_REPO_SELF_REINSTALL=off
S="$HOME/.local/share/semio/provisioning-folder-stays-stage"; F="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🚨️emergency/🧽️reclaim/🧪️tests/🟦️.ts"
python3 -I "$(dirname "$0")/banned-check.py" "$F" || exit 3
python3 -I "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/EVERY-WORKER-READY-AND-SELF-HEALING/overlay-holds-stage.py" "provisioning-folder-stays-stage" nice -n 15 repo stage test "$S" --language en -- "$F"; a=$?
python3 -I "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/EVERY-WORKER-READY-AND-SELF-HEALING/overlay-holds-stage.py" "provisioning-folder-stays-stage" nice -n 15 repo stage typecheck "$S" --language en -- "$F"; b=$?
echo "provisioning tests exit $a, types exit $b"; [ $a -eq 0 ] && [ $b -eq 0 ]
