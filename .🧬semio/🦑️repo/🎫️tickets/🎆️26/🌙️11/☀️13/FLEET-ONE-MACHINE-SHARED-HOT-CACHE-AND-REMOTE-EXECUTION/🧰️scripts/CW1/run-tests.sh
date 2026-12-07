#!/bin/zsh
# usage: run-tests.sh <overlay> <log> <test files...>  (runs under proof-slot)
O=$1; L=$2; shift 2
cd "$O" && env BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 SEMIO_TEST_PYTHON_BINARY=/Users/ueli/Documents/semio/.cache/b/t/m/python/interpreters/cpython-3.14.4-macos-aarch64-none/bin/python3.14 SEMIO_TEST_ARTIFACT_DIR=/Users/ueli/semio-wave-sp/1206/CW1/art "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/proof-slot.sh" CW1 "/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun" test --timeout 120000 "$@" > "$L" 2>&1
