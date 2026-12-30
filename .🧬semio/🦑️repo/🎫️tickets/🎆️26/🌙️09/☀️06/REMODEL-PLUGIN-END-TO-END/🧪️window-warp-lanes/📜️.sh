#!/bin/sh
# Proves that the scalar and the four-lane window warp give identical bits and times both in V8. usage: 📜️.sh [source tree]
set -eu
here=$(cd "$(dirname "$0")" && pwd)
source="${1:-$HOME/.rb/rc-bdc1}"
out="$here/../🗑️generated/28/speed/lanes"
mkdir -p "$out"
cp "$source/✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🌫️dense/🧩️patch-match-stereo/🧮️window-warp/🦀️.rs" "$out/warp.rs"
cp "$here/🦀️.rs" "$out/lib.rs"
cp "$here/🟨️.mjs" "$out/run.mjs"
cd "$source"
rustc=$(rustup which rustc)
"$rustc" --edition=2024 --crate-type=cdylib --target wasm32-unknown-unknown -Copt-level=3 -Cpanic=abort "$out/lib.rs" -o "$out/scalar.wasm"
"$rustc" --edition=2024 --crate-type=cdylib --target wasm32-unknown-unknown -Copt-level=3 -Cpanic=abort -Ctarget-feature=+simd128 "$out/lib.rs" -o "$out/lanes.wasm"
node "$out/run.mjs"
