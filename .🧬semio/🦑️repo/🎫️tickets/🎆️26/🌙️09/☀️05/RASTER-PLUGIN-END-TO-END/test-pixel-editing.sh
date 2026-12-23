#!/usr/bin/env bash
# Release run of the pixel editing laws, which the pixels companion crate of the framework workspace holds.
cd "$(dirname "$0")/../../../../../../.." || exit 2
export SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off RUST_MIN_STACK=67108864
repo capacity run --memory=1024 --cpu=2 -- repo cargo --store=shared --configuration=release --parallelism=2 -- test --manifest-path "🧰️framework/Cargo.toml" --no-fail-fast -p semio-framework-pixels-tests --lib -- "$@"
echo "end rc=$?"
