#!/usr/bin/env bash
# Release wasm32-wasip2 build of the Energy initialization lib alone; records exit in the log.
cd "$(dirname "$0")/../../../../../../.." || exit 1
G="$(cd "$(dirname "$0")" && pwd)/🗑️generated"; L="$G/mg-release-init.log"
SEMIO_LANGUAGE=en repo cargo --configuration=release --store=shared --parallelism=1 -- build --locked --offline --lib --target wasm32-wasip2 --manifest-path "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/Cargo.toml" -p semio-s-artifact-energy-model-initialization > "$L" 2>&1
echo "exit=$?" >> "$L"
