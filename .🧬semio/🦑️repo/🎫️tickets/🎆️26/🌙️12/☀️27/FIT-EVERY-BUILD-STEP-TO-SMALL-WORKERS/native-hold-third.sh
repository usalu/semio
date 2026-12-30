#!/bin/sh
export SEMIO_LAND_REMOTE=never SEMIO_LAND_RUST_REMOTE=never SEMIO_REPO_CHANGES=off
# ✋️ The law of the bootstrap hold with a real invented checkout.
export SEMIO_REPO_SELF_REINSTALL=off
N='🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🧪️tests'
repo stage test "$HOME/.local/share/semio/native-build-asks-the-hold-stage" --language=en -- "$N/✋️hold/🟦️.ts"; echo "[check] hold: exit $?"
