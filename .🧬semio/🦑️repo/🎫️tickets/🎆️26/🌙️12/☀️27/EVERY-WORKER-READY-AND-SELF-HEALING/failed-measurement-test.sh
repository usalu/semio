#!/bin/sh
# 🎈️ Runs the test of the failed measurement on the chain up to its stage, in a copy with real folders, under the write guard. A folder that is there already is used as it is. Usage: failed-measurement-test.sh <scratch folder>
R=/Users/ueli/Documents/semio; cd "$R" || exit 2; X="$1"; T="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27"; G="$T/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/no-write-to-live.sh"
P="🧰️framework/🔨️modules/🏃️process"; [ -d "$X/chain" ] || { mkdir -p "$X/chain"; for s in ended-runs-teach-their-need mandatory-booking-is-kept a-service-grant-names-its-standing a-failed-measurement-counts-in-full; do cp -R "$HOME/.local/share/semio/$s-stage/tree/" "$X/chain/"; done; }
[ -d "$X/c" ] || sh "$G" python3 -I "$T/EVERY-WORKER-READY-AND-SELF-HEALING/mirror2.py" "$X/c" "$X/chain" "$P" || exit 3
export SEMIO_REPO_SELF_REINSTALL=off BUN_RUNTIME_TRANSPILER_CACHE_PATH=0
repo capacity run --memory=512 -- sh "$G" sh -c 'cd "$1" && exec timeout 240 nice /Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun test "./$2"' sh "$X/c" "$P/🏗️build/🌡️host-capacity/🧪️tests/🎈️unadmitted-charge/🟦️.ts"; a=$?
echo "failed measurement test exit $a"; exit $a
