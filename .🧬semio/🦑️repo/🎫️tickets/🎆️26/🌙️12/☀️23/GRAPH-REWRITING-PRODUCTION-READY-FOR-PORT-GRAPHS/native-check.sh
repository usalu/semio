#!/bin/sh
# 🩺️ Checks rewriting crates with their tests in the frozen copy with plain Cargo and an own target directory. Usage: native-check.sh <log name> -p <crate> …
T="$(cd "$(dirname "$0")" && pwd)"; name=$1; shift
sh "$T/site/trinity.sh" sync > /dev/null || exit 1
mkdir -p "$T/🗑️generated/native"
cd "$T/../GIS-PLUGIN-PRODUCTION-READY/site" || exit 1
export GIS_TARGET="$HOME/.g/target-native" GIS_BUILD_CORES="${GIS_BUILD_CORES:-3}" RUST_MIN_STACK=134217728
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
sh plain-cargo.sh check --tests --keep-going --manifest-path "✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/Cargo.toml" "$@" > "$T/🗑️generated/native/$name.log" 2>&1
code=$?; L="$T/🗑️generated/native/$name.log"
echo "exit $code"; grep -aE '^test result|^test .*FAILED|panicked at|^error(\[|:)' "$L" | sort | uniq -c | sort -rn | head -60 | cut -c1-260
exit $code
