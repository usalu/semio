#!/bin/sh
export SEMIO_LAND_REMOTE=never SEMIO_LAND_RUST_REMOTE=never SEMIO_REPO_CHANGES=off
# 🗜️ The laws of the operation catalogue and its frozen copy with the repair, then the same law on live (must be red).
O='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/🧪️tests'
repo stage test "$HOME/.local/share/semio/operation-catalogue-repair-stage" --language=en -- "$O/🗜️runtime/🟦️.ts" "$O/🟦️.ts"; echo "[check] tests: exit $?"
repo test file "$O/🗜️runtime/🟦️.ts" --language=en; echo "[check] live (must be 1, and more than 0 tests): exit $?"
