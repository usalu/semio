#!/usr/bin/env bash
# Usage: l1-sweep.sh <copy> <log-name>. Runs the load grant sweep of the raster mounted test crate in <copy>. Needs a build slot.
ticket=$(cd "$(dirname "$0")" && pwd); cd "$ticket/../../../../../../.." || exit 2
M="$1/✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml"; log="$ticket/🗑️generated/$2.txt"; mkdir -p "$ticket/🗑️generated"
export SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off RUST_MIN_STACK=67108864
repo capacity run --memory=${RASTER_MEMORY:-1536} --cpu=2 -- repo cargo --store=shared --configuration=prototype --parallelism=2 -- test --no-fail-fast --lib --manifest-path "$M" -p semio-s-artifact-raster-raster-editor-mounted-tests -- demo_load_ --nocapture --test-threads=1 > "$log" 2>&1
rc=$?
grep -aE -A8 '^error(\[E|: )' "$log" | cut -c1-240 | head -80
grep -aE -A12 '^test .*demo_load|^test result|panicked' "$log" | head -120
echo "$2 rc=$rc log=$log"; exit $rc
