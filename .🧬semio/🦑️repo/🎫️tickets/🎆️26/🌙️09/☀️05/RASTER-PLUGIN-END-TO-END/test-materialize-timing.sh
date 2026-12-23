#!/usr/bin/env bash
# Release run of the tile and materialize tests; arguments go to the test binary (a name filter, --ignored).
cd "$(dirname "$0")/../../../../../../.." || exit 2
export SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off
repo capacity run --memory=1024 --cpu=2 -- repo cargo --store=shared --configuration=release --parallelism=2 -- test --locked --no-fail-fast -p semio-framework-pixels-tiles -p semio-framework-pixels-materialize -- --nocapture "$@"
echo "end rc=$?"
