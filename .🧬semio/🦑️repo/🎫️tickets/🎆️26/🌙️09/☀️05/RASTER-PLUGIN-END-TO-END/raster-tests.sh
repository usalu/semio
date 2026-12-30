#!/bin/sh
# 🧪️ Raster tests over the frozen copy, offline: lends the raster workspace the root lock and drops the undownloaded lopdf dev-dependency for the run only; arguments are cargo test arguments.
C=${RASTER_TEST_SOURCE:-/Users/ueli/.l/raster/check}
R="$C/✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster"
F="$R/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🏭️format-bridges/📦️packages/🦀️rust/Cargo.toml"
T=$(cd "$(dirname "$0")" && pwd) || exit 1
B="$T/🗑️generated/native-law-lock"
mkdir -p "$(dirname "$B")" && mkdir "$B" || exit 1
restore() {
    status=$?
    trap - EXIT INT TERM
    if [ -f "$B/active" ]; then
        cp "$B/formats.toml" "$F" && cp "$B/raster.lock" "$R/Cargo.lock" || exit 1
    fi
    rm -f "$B/formats.toml" "$B/raster.lock" "$B/formats.test" "$B/active"
    rmdir "$B" || exit 1
    exit "$status"
}
trap restore EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
cp "$F" "$B/formats.toml" && cp "$R/Cargo.lock" "$B/raster.lock" || exit 1
sed '/^lopdf/d' "$B/formats.toml" > "$B/formats.test" || exit 1
touch "$B/active" && cp "$B/formats.test" "$F" && cp "$C/Cargo.lock" "$R/Cargo.lock" || exit 1
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
sh "$T/frozen-check.sh" "${RASTER_TEST_OPERATION:-test}" --offline --manifest-path "$R/Cargo.toml" "$@"
