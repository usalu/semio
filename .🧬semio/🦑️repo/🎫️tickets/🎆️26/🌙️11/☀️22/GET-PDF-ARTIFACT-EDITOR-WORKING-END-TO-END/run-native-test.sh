#!/bin/sh
# usage: run-native-test.sh <manifest-dir> <test-binary> <filter...>
set -e
root=/Users/ueli/Documents/semio
dir="$1"; bin="$2"; shift 2
cd "$root"
CARGO_MANIFEST_DIR="$root/$dir" RUST_MIN_STACK=67108864 RUST_TEST_THREADS=1 exec repo capacity run --memory=3072 -- "$root/$bin" "$@" --nocapture
