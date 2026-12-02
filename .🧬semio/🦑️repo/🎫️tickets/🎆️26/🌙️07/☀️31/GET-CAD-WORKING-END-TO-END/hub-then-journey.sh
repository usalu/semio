#!/bin/sh
# 🔁️ One browser iteration: rebuilds the hub wasm through admit.sh (repo capacity), then provisions, serves and runs the editing journey directly (prio-stage-journey.sh).
# Usage: hub-then-journey.sh
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
WASM_MB=4400 ONLY_HUB=1 sh "$here/native-wasm-build.sh"; echo "hub exit $?"
sh "$here/prio-stage-journey.sh"
