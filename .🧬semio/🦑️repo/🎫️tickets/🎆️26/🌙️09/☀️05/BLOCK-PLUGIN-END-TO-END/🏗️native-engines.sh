#!/usr/bin/env bash
# 🕸️ Builds the surface, editor and node-graph browser engines from the frozen copy exactly as the canonical wasm target does
# (wasm-pack --profile release --target web) and publishes them into the copy's products root.
T=$(cd "$(dirname "$0")" && pwd); F=/private/tmp/claude-501/s/068211072079/scratchpad/f; R=$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin
C=/Users/ueli/Documents/semio/.cache/b/r/m/cargo/home; OPT=$(ls -d /Users/ueli/Documents/semio/.cache/b/t/m/binaryen/130/*/bin | head -1)
unset RUSTFLAGS CARGO_ENCODED_RUSTFLAGS CARGO_BUILD_RUSTFLAGS
export PATH=$C/bin:$OPT:$R:$PATH SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=release SEMIO_WORKSPACE_ROOT=$F CARGO_HOME=$C CARGO_BUILD_RUSTC=$R/rustc CARGO_BUILD_RUSTC_WRAPPER= RUSTC_WRAPPER= CARGO_TARGET_DIR=/private/tmp/claude-501/s/068211072079/scratchpad/engines CARGO_BUILD_JOBS=${J:-4} CARGO_TERM_COLOR=never
E="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph"
for row in "🧰️framework/🔨️modules/✍️editor|framework_editor|901f7777ac37d0b41cc143fe" "🧰️framework/🔨️modules/🗺️surface|framework_surface|c31d3002bfa916304f57c297" "$E|framework_os_node_graph|0eac234ec2c308c96333b196"; do
 IFS='|' read -r owner name hash <<< "$row"
 out=/private/tmp/claude-501/s/068211072079/scratchpad/engine-out/$name; s=$(date +%s)
 (cd "$F/$owner/🧩️component/📦️packages/🦀️rust" && wasm-pack build --mode no-install --profile release --target web --out-dir "$out" --out-name "$name" --no-pack) > "$T/🗑️generated/engine-$name.log" 2>&1; x=$?
 echo "$name exit $x after $(($(date +%s)-s))s"; [ $x = 0 ] || { grep -aE '^error|Error' "$T/🗑️generated/engine-$name.log" | head -8; continue; }
 dest=$F/.cache/b/p/m/browser/release/wasm-packages/$hash; mkdir -p "$dest"
 for f in ${name}_bg.wasm $name.js $name.d.ts ${name}_bg.wasm.d.ts; do cp "$out/$f" "$dest/$f"; (cd "$dest" && shasum -a 256 "$f" | sed "s/  /  $hash\//"); done | tee "$T/🗑️generated/engine-$name.sha256"
 cp "/Users/ueli/Documents/semio/.cache/b/p/m/browser/release/wasm-packages/$hash/package.json" "$dest/package.json"; ls -l "$dest/${name}_bg.wasm" | awk '{print "bytes",$5}'
done
