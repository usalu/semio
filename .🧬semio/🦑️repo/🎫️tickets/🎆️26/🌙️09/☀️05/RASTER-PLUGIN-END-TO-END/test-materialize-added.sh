#!/usr/bin/env bash
# Release run of the materialize, pixel tile and tiled flood tests; arguments go to the test binary.
cd "$(dirname "$0")/../../../../../../.." || exit 2
export SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off
repo capacity run --memory=1024 --cpu=2 -- repo cargo --store=shared --configuration=release --parallelism=2 -- test --no-fail-fast -p semio-framework-pixels-resample -p semio-framework-pixels-materialize -- --nocapture "$@"
echo "end rc=$?"
