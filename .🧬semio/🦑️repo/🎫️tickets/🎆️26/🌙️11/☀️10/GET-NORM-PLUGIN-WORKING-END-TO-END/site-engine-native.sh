#!/bin/sh
# 🛟️ site-engine-native.sh [surface|editor|graph|fonts…]: builds the site's browser engines in ~/norms-web with plain cargo, wasm-bindgen and wasm-opt while `repo` is unavailable, and publishes each where the Vite build reads it. One build folder for all engines. Prints seconds, peak resident memory of the largest process and compiled units.
# 🧠️ JOBS (3). Ends below 25 % free memory or 15.5 GB of free disk before a start, and below 15.5 GB during it.
# @see ./site-build.sh
set -eu
here=$(cd "$(dirname "$0")" && pwd)
live=$(cd "$here/../../../../../../.." && pwd)
tree=${SITE_TREE:-$HOME/norms-web}
tc="$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"
bun=$(ls "$live"/.cache/b/t/m/bun/*/bun | head -1)
wasm_opt=$(ls "$live"/.cache/b/t/m/binaryen/*/*/bin/wasm-opt | head -1)
cargo_home="$live/.cache/b/r/m/cargo/home"
export PATH="$tc:/usr/bin:/bin:/usr/sbin:/sbin" RUSTC="$tc/rustc" RUSTC_WRAPPER= CARGO_BUILD_RUSTC="$tc/rustc" CARGO_BUILD_RUSTC_WRAPPER= CARGO_NET_OFFLINE=true CARGO_HOME="$cargo_home"
export CARGO_BUILD_BUILD_DIR="$tree/.out/norms/engine-build" SEMIO_BUILD_MODE=release SEMIO_WORKSPACE_ROOT="$tree" CARGO_PROFILE_RELEASE_OPT_LEVEL=z CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_PROFILE_RELEASE_DEBUG=0 CARGO_PROFILE_RELEASE_INCREMENTAL=false
free_mb() { df -k "$HOME" | awk 'END{printf "%d", $4*1024/1e6}'; }
[ $# -gt 0 ] || set -- surface editor graph fonts
for step in "$@"; do
  if [ "$step" = fonts ]; then
    mkdir -p "$tree/.out/norms/fonts"; began=$(date +%s); log="$here/🗑️generated/native-fonts.log"
    (cd "$tree" && nice -n 5 "$tc/cargo" build -j "${JOBS:-3}" --release --locked --offline --bin pack-typst-font-assets --manifest-path "$tree/🧰️framework/🔨️modules/🖼️canvas/🔤️fonts/📦️packages/🦀️rust/Cargo.toml" --target-dir "$tree/.out/norms/engine-target") > "$log" 2>&1 || { tail -30 "$log"; exit 1; }
    asset="$tree/.out/norms/fonts/asset"
    "$tree/.out/norms/engine-target/release/pack-typst-font-assets" "$asset"
    "$bun" "$here/site-publish-engine.ts" fonts "$asset"
    echo "[native] fonts: done in $(($(date +%s) - began)) s, disk $(free_mb) MB free"; continue
  fi
  case $step in
    surface) owner='🧰️framework/🔨️modules/🗺️surface/📦️packages/🦀️rust' base=framework_surface ;;
    editor) owner='🧰️framework/🔨️modules/✍️editor/📦️packages/🦀️rust' base=framework_editor ;;
    graph) owner='🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/📦️packages/🦀️rust' base=framework_os_node_graph ;;
    *) echo "unknown engine $step" >&2; exit 2 ;;
  esac
  memory=$(memory_pressure 2>/dev/null | sed -n 's/.*free percentage: \([0-9]*\)%.*/\1/p')
  [ "${memory:-0}" -ge 25 ] && [ "$(free_mb)" -ge 15500 ] || { echo "[native] $step: not started, memory ${memory:-?} % free, disk $(free_mb) MB"; exit 3; }
  component="$tree/${owner%/📦️packages/🦀️rust}/🧩️component/📦️packages/🦀️rust"
  lib=$(sed -n 's/^name = "\(.*\)"/\1/p' "$component/Cargo.toml" | head -1 | tr - _)
  target="$tree/.out/norms/engine-target" out="$tree/.out/norms/engines/$base" log="$here/🗑️generated/native-$step.log"
  mkdir -p "$here/🗑️generated"; began=$(date +%s); echo "[native] $step: start $(date +%T)"
  (cd "$tree" && exec /usr/bin/time -l nice -n 5 "$tc/cargo" build -j "${JOBS:-3}" --release --locked --offline --lib --target wasm32-unknown-unknown --manifest-path "$component/Cargo.toml" --target-dir "$target") > "$log" 2>&1 &
  pid=$!
  while kill -0 "$pid" 2>/dev/null; do sleep 5; [ "$(free_mb)" -ge 15500 ] || { echo "[native] disk below 15.5 GB, ending"; pkill -TERM -P "$pid"; }; done
  wait "$pid" || { grep -A8 '^error' "$log" | head -30; echo "[native] $step: cargo failed after $(($(date +%s) - began)) s"; exit 1; }
  built=$(($(date +%s) - began))
  rm -rf "${out:?}"; mkdir -p "$out"
  "$cargo_home/bin/wasm-bindgen" --target web --typescript --out-dir "$out" --out-name "$base" "$target/wasm32-unknown-unknown/release/$lib.wasm"
  "$wasm_opt" -Oz --strip-debug --strip-producers --enable-bulk-memory --enable-bulk-memory-opt --enable-call-indirect-overlong --enable-extended-const --enable-multivalue --enable-mutable-globals --enable-nontrapping-float-to-int --enable-reference-types --enable-sign-ext "$out/${base}_bg.wasm" -o "$out/${base}_bg.wasm"
  "$bun" "$here/site-publish-engine.ts" "$owner" "$out" | head -1
  echo "[native] $step: done, cargo $built s, total $(($(date +%s) - began)) s, $(grep -cE '^ *Compiling ' "$log") units, peak $(awk '/maximum resident set size/{printf "%d", $1/1048576}' "$log") MB, wasm $(stat -f %z "$out/${base}_bg.wasm") bytes, disk $(free_mb) MB free"
done
