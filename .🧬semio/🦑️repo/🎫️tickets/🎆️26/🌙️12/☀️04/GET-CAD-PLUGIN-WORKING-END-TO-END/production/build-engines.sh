#!/usr/bin/env bash
# 🕸️ Builds the web engines in release mode with cargo and wasm-bindgen from an own clone of the sources, keeps them in ~/.sbc/tools and puts them into the products store.
# Usage: build-engines.sh [surface|editor|graph|spatial-session ...]   JOBS=3 MEMORY_MB=2000 REFREEZE=1
set -eu -o pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
LIVE="${HERE%%/.🧬semio/*}"
ROOT_DIR="${ENGINE_ROOT:-$HOME/.sbc/e}"
SOURCE="${ENGINE_SOURCE:-$ROOT_DIR/s}"
TOOLCHAIN="$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"
BINDGEN="$HOME/.sbc/tools/bin/wasm-bindgen"
export BOOT_LIVE_ROOT="$LIVE" BOOT_SOURCE_ROOT="$SOURCE" SEMIO_LANGUAGE="${SEMIO_LANGUAGE:-en}" SEMIO_BUILD_MODE=prototype
BUN="$(find "$LIVE/.cache/b/t/m/bun" -type f -name bun -perm +111 | head -1)"
[ $# -gt 0 ] && PICK=("$@") || PICK=(surface editor graph spatial-session)
mkdir -p "$ROOT_DIR"
if [ -z "${ENGINE_SOURCE:-}" ] && { [ ! -f "$SOURCE/.frozen" ] || [ "${REFREEZE:-0}" = 1 ]; }; then
  python3 -I "$HERE/boot-live-freeze.py" "$LIVE" "$SOURCE"
  "$BUN" "$HERE/boot-live.ts" manifests
fi
for id in "${PICK[@]}"; do
  args=()
  while IFS= read -r -d '' one; do args+=("$one"); done < <("$BUN" "$HERE/build-engines.ts" cargo-arguments "$id")
  read -r base < <("$BUN" "$HERE/build-engines.ts" list | awk -v id="$id" '$1==id {print $2}')
  echo "$(date +%T) $id: cargo"
  (cd "$LIVE" && bash "$HERE/granted.sh" "${MEMORY_MB:-2000}" 3 env -C "$SOURCE" PATH="$TOOLCHAIN:$PATH" CARGO_HOME="$LIVE/.cache/b/r/m/cargo/home" CARGO_BUILD_RUSTC="$TOOLCHAIN/rustc" CARGO_BUILD_RUSTC_WRAPPER= RUSTC_WRAPPER= \
    CARGO_BUILD_TARGET_DIR="$ROOT_DIR/t" CARGO_BUILD_BUILD_DIR="$ROOT_DIR/b" CARGO_INCREMENTAL=0 CARGO_TERM_COLOR=never "$TOOLCHAIN/cargo" "${args[@]}" -j "${JOBS:-3}")
  case "$id" in
    surface) crate=semio_framework_surface_component ;;
    editor) crate=semio_framework_editor_component ;;
    graph) crate=semio_os_node_graph_component ;;
    spatial-session) crate=semio_s_spatial_kernel_semio_session_component ;;
  esac
  wasm="$ROOT_DIR/t/wasm32-unknown-unknown/release/$crate.wasm"
  [ -f "$wasm" ] || { echo "$id: no component wasm"; exit 1; }
  rm -rf "$ROOT_DIR/pkg/$id"
  "$BINDGEN" "$wasm" --out-dir "$ROOT_DIR/pkg/$id" --out-name "$base" --target web --typescript
  "$BUN" "$HERE/build-engines.ts" keep "$id" "$ROOT_DIR/pkg/$id"
  ls -l "$ROOT_DIR/pkg/$id"
done
"$BUN" "$HERE/build-engines.ts" restore
