#!/bin/sh
# Standalone build of the codec and its tests: the real deflate sources against a minimal stand-in for the value crate.
set -e
ROOT="${1:-$HOME/raster-features-psd}"
H="$(cd "$(dirname "$0")" && pwd)"
OUT="${TMPDIR:-/tmp}/psd-standalone"
mkdir -p "$OUT"
rustc --edition 2021 --crate-type rlib --crate-name semio_framework_value -O "$H/value_shim.rs" --out-dir "$OUT"
rustc --edition 2021 --crate-type rlib --crate-name semio_framework_deflate -O -A warnings "$H/deflate_shim.rs" --extern semio_framework_value="$OUT/libsemio_framework_value.rlib" --out-dir "$OUT"
rustc --edition 2021 --test --crate-name psd_tests -O "$ROOT/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🦀️.rs" --extern semio_framework_deflate="$OUT/libsemio_framework_deflate.rlib" --extern semio_framework_value="$OUT/libsemio_framework_value.rlib" -L "$OUT" -o "$OUT/psd_tests"
"$OUT/psd_tests"
