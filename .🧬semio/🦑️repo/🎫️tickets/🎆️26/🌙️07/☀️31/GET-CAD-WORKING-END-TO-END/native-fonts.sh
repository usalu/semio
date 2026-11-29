#!/bin/sh
# 🔤️ Builds the packed guestslim typst font asset natively (the work of `semio-os-infinite:fonts`: cargo bin `pack-typst-font-assets` writes `🔤️guestslim-typst-fonts.bin`) and places it into the prototype plugin-modules vendor folder.
# @see ./native-stage-support.ts
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd); root=$(CDPATH= cd -- "$here/../../../../../../.." && pwd)
tgt=/Users/ueli/t/cad-tools; m="$root/🧰️framework/🔨️modules/🖼️canvas/🔤️fonts/📦️packages/🦀️rust"
(cd "$m" && env -u RUSTC_WRAPPER CARGO_BUILD_RUSTC_WRAPPER= CARGO_BUILD_RUSTC=rustc CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=$tgt cargo build -j 2 --release --config "$root/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧵️plain-cargo/⚙️.toml" --bin pack-typst-font-assets)
out="$root/.cache/b/p/m/infinite/prototype/fonts"; mkdir -p "$out"
"$tgt/release/pack-typst-font-assets" "$out/🔤️guestslim-typst-fonts.bin"
