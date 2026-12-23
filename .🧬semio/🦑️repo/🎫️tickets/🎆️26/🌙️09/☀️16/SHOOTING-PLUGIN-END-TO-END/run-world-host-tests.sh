#!/bin/sh
# 🧪 Runs the native world-host tests named by the first argument.
T="$(cd "$(dirname "$0")" && pwd)"
cd "$T/../../../../../../.." || exit 1
SEMIO_UNIT_CACHE_REMOTE=off repo --language=en capacity run --memory=1500 -- repo --language=en cargo --store=shared --configuration=prototype -- test --no-fail-fast --manifest-path "🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/📦️packages/🦀️rust/Cargo.toml" -p semio-os-infinite-world-host "$@" > "$T/🗑️generated/world-host-tests.log" 2>&1
echo "exit $?"
grep -aE "^error|test result|FAILED|panicked|^test .*(ok|FAILED)" "$T/🗑️generated/world-host-tests.log" | cut -c1-240 | tail -40
