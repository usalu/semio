#!/usr/bin/env bash
# The pixels companion laws against a private copy of the framework workspace: $1 is the folder that holds `🧰️framework`.
cd "$(dirname "$0")/../../../../../../.." || exit 2
export SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off RUST_MIN_STACK=67108864
copy="$1"; shift
repo capacity run --memory=1024 --cpu=2 -- repo cargo --store=shared --configuration=release --parallelism=2 -- test --manifest-path "$copy/🧰️framework/Cargo.toml" --no-fail-fast -p semio-framework-pixels-tests --lib -- "$@"
echo "end rc=$?"
