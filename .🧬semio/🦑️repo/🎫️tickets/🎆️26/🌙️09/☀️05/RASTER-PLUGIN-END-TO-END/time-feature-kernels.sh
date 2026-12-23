#!/usr/bin/env bash
cd "$(dirname "$0")/../../../../../../.." || exit 2
export SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off
repo capacity run --memory=1536 --cpu=2 -- repo cargo --store=shared --configuration=release --parallelism=2 -- test --locked --no-fail-fast -p semio-framework-pixels-resample -p semio-framework-pixels-adjust -- --ignored --nocapture
echo "end rc=$?"
