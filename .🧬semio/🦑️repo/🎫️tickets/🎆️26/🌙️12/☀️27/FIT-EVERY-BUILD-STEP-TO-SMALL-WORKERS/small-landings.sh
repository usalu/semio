#!/bin/sh
export SEMIO_LAND_REMOTE=never SEMIO_LAND_RUST_REMOTE=never SEMIO_REPO_CHANGES=off
# 🪶️ The three small stages that restart nothing, in one step: tests of the reboot grant, laws of the catalogue, types of strict-types.
T="$HOME/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS"
"$T/reboot-grant-checks.sh"
"$T/catalogue-checks.sh"
node "$HOME/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/type-check-stage.ts" strict-types-stage reboot-grant-tests-stage; echo "[check] types: exit $?"
