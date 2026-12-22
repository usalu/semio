#!/bin/sh
# 🔎️ Checks the whole WGPU component for the browser target and lists every compile error at once.
T="$(cd "$(dirname "$0")" && pwd)"
cd "$T/../../../../../../.." || exit 1
L="$T/🗑️generated/component-check.log"
SEMIO_UNIT_CACHE_REMOTE=off repo --language=en cargo --store=shared --configuration=prototype -- check --keep-going --target wasm32-unknown-unknown --manifest-path "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧩️component/📦️packages/🦀️rust/Cargo.toml" -p semio-renderer-wgpu-component > "$L" 2>&1
echo "exit $?"
grep -aE -A8 "^error(\[E|: could not compile)" "$L" | cut -c1-300 | head -150
