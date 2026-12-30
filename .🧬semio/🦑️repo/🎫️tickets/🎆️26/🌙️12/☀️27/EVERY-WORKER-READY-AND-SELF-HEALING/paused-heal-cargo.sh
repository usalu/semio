#!/bin/sh
export SEMIO_REPO_CHANGES=off
export SEMIO_LAND_RUST_REMOTE=never
export SEMIO_LAND_REMOTE=never
# Type check of the Rust twin of the healer rules (library and tests, no binary) with paused-heal-leaves-deliberate-stops-stage.
cd /Users/ueli/Documents/semio || exit 2
export SEMIO_REPO_SELF_REINSTALL=off
timeout --signal=TERM 2400 python3 -I "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/EVERY-WORKER-READY-AND-SELF-HEALING/overlay-holds-stage.py" "paused-heal-leaves-deliberate-stops-stage" nice -n 15 repo stage cargo "$HOME/.local/share/semio/paused-heal-leaves-deliberate-stops-stage" --store=shared --configuration=prototype --language=en -- check --locked -p semio-framework-replica-sidecars --tests; a=$?
echo "paused-heal cargo check exit $a"; exit $a
