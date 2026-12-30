#!/bin/sh
# ⚙️ The three raster engine crates from the frozen checked copy with pinned cargo, offline, target inside the compiler image.
I=/Users/ueli/.l/raster/o/3f08/x/p-3e0745ab/m
B=/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin
C=/Users/ueli/.l/raster/check
O=/Users/ueli/.l/raster/engines
cd "$C" || exit 1
export PATH="$B:$PATH" CARGO_HOME="$I/cargo/home" RUSTC="$B/rustc" RUSTC_WRAPPER="" CARGO_TARGET_DIR="$I/engines/t" CARGO_BUILD_BUILD_DIR="$I/engines/b" SEMIO_BUILD_MODE=release CARGO_TERM_COLOR=never
mkdir -p "$O"
shasum -a 256 Cargo.lock > "$O/Cargo.lock.before"
for crate in ${ENGINES:-'🧰️framework/🔨️modules/✍️editor:semio_framework_editor_component' '🧰️framework/🔨️modules/🗺️surface:semio_framework_surface_component' '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph:semio_os_node_graph_component'}; do
  folder=${crate%:*}; name=${crate##*:}
  "$B/cargo" build -j 3 --offline --lib --manifest-path "$C/$folder/🧩️component/📦️packages/🦀️rust/Cargo.toml" --profile release --target wasm32-unknown-unknown --config "$C/.cargo/config.toml" && cp "$I/engines/t/wasm32-unknown-unknown/release/$name.wasm" "$O/" && echo "ENGINE $name ok" || echo "ENGINE $name FAILED"
done
shasum -a 256 Cargo.lock > "$O/Cargo.lock.after"
echo ENGINES-DONE
