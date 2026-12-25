#!/usr/bin/env bash
# Usage: l1-mounted-build.sh. Checks the crates of the overflow probe in /private/tmp/l1, then builds the mounted test crate without running it. Needs a build slot.
ticket=$(cd "$(dirname "$0")" && pwd); cd "$ticket/../../../../../../.." || exit 2
export SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off RUST_MIN_STACK=67108864
log="$ticket/🗑️generated/l1-probe-check.txt"; mkdir -p "$ticket/🗑️generated"
repo capacity run --memory=1280 --cpu=2 -- repo cargo --store=shared --configuration=prototype --parallelism=1 -- check --lib --manifest-path "/private/tmp/l1/✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml" -p semio-framework-value-control-contract -p semio-framework-job-context -p semio-plugin-instance-ladders > "$log" 2>&1
rc=$?; grep -aE -A8 '^error(\[E|: )' "$log" | cut -c1-240 | head -60; echo "probe check rc=$rc log=$log"; [ $rc = 0 ] || exit $rc
RASTER_MEMORY=1280 python3 -I "$ticket/l1-mounted.py" /private/tmp/l1 l1-mounted
