#!/bin/sh
export SEMIO_LAND_REMOTE=never SEMIO_LAND_RUST_REMOTE=never SEMIO_REPO_CHANGES=off
# 🚫️ The law and its neighbours with the stage, the law alone on live's code (must be red), and the type check.
export SEMIO_REPO_SELF_REINSTALL=off
D='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery'
repo stage test "/Users/ueli/.local/share/semio/store-never-compacted-by-recovery-stage" --language=en -- "$D/🗃️replica-store/🧪️tests/🚫️never-by-itself/🟦️.ts" "$D/🧪️tests/🟦️.ts" "$D/🧪️tests/📥️need/🟦️.ts" "$D/🩺️diagnostic/🧪️tests/🟦️.ts" "$D/🧪️tests/🌊️volume-floor/🟦️.ts"; echo "[check] with the stage: exit $?"
repo stage test "/Users/ueli/.local/share/semio/store-never-compacted-RED-CHECK-stage" --language=en -- "$D/🗃️replica-store/🧪️tests/🚫️never-by-itself/🟦️.ts"; echo "[check] law on live's code, red expected: exit $?"
node "$HOME/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/type-check-stage.ts" reclaim-request-type-stage store-never-compacted-by-recovery-stage; echo "[check] types: exit $?"
