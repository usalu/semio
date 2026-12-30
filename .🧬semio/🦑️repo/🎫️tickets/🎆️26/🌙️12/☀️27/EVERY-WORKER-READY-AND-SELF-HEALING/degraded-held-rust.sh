#!/bin/sh
export SEMIO_REPO_SELF_REINSTALL=off
export SEMIO_REPO_CHANGES=off
export SEMIO_LAND_RUST_REMOTE=never
export SEMIO_LAND_REMOTE=never
# degraded-held-stage: the native tests of the fleet command and the fleet status core. One hub step.
cd /Users/ueli/Documents/semio || exit 2
F="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status"
python3 -I "$(dirname "$0")/overlay-holds-stage.py" "degraded-held-stage" timeout --signal=TERM 2580 nice -n 10 repo stage cargo "$HOME/.local/share/semio/degraded-held-stage" --store=shared --configuration=prototype --language en -- test -p semio-framework-repo-cli-fleet-command -p semio-framework-repo-fleet-status; a=$?
echo "degraded held rust exit $a"; exit $a
