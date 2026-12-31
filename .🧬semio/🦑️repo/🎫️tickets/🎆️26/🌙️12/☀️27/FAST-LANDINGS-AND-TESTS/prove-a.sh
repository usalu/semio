#!/bin/sh
# ⛓️ Joined step of the next two landings, light copies only: the new test of a check stage on live's text (must be red, exit 1), then all tests of part A of the gate chain. Start through hub-slot.py. Usage: sh prove-a.sh
O="$(cd "$(dirname "$0")" && pwd -P)"; T="${O%/*}"; cd "${T%/.🧬semio/*}" || exit 9; H="$HOME/.local/share/semio"; X="$H/red-fleet-runs"
P="🧰️framework/🔨️modules/🏃️process"; L="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"; F="$L/🏗️build/🌐️remote-execution/🗓️scheduler/🚰️drain/🧪️tests/🟦️.ts"; G="$T/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/no-write-to-live.sh"
export SEMIO_REPO_SELF_REINSTALL=off BUN_RUNTIME_TRANSPILER_CACHE_PATH=0
[ -e "$X" ] || { mkdir -p "$X" && sh "$G" python3 -I "$O/mirror-clone.py" "$X/m" "$H/a-held-class-holds-fleet-runs-too-red-CHECK-ONLY-stage/tree" "$P" "$L"; } || exit 6
repo capacity run --memory=512 -- sh "$G" sh -c 'cd "$1" && shift && exec timeout 240 nice /Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun test "$@"' sh "$X/m" "./$F" 2>&1 | tail -40
echo "red run done $(date +%T); its verdict is in the lines above"
exec sh "$O/prove-chain.sh" 0 1 "$H/chain-a" 80 ended-runs-teach-their-need-stage mandatory-booking-is-kept-stage three-gate-tests-follow-their-contract-stage
