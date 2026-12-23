#!/bin/sh
# 📐️ Builds one test crate with -Zprint-type-sizes and keeps the types of at least MIN bytes: sh type-sizes.sh <package> <out>
cd /Users/ueli/Documents/semio || exit 1
T="$(dirname "$0")"
NATIVE_FIRST=1 NATIVE_MEMORY=2600 sh "$T/native-cargo.sh" rustc --offline -p "$1" --lib --profile test -- -Zprint-type-sizes 2>"$2.log" | awk -v min="${MIN:-12000}" '/^print-type-size type: / { n = $0; sub(/ bytes, alignment.*/, "", n); sub(/.*: /, "", n); keep = (n + 0 >= min) } keep' > "$2"
