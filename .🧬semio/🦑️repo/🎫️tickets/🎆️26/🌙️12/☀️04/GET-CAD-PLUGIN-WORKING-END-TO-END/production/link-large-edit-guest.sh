#!/usr/bin/env bash
# 🔗️ Reuses the named guest's compiled dependencies and bounds the final component linker.
set -eu -o pipefail

here=$(cd "$(dirname "$0")" && pwd)
live=${here%%/.🧬semio/*}
build=${ROOT_DIR:-$HOME/.sbc}
source_tree="$build/s"
driver_tree="$live"
toolchain="$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"
bun=$(find "$live/.cache/b/t/m/bun" -type f -name bun -perm +111 | head -1)
if [ -n "${CAD_LINK_SOURCE_ROOT:-}" ] || [ -n "${CAD_LINK_SOURCE_DIGEST:-}" ]; then
  source_tree="${CAD_LINK_SOURCE_ROOT:?Set CAD_LINK_SOURCE_ROOT with CAD_LINK_SOURCE_DIGEST}"
  "$bun" "$here/verify-link-source.ts" "$source_tree" "${CAD_LINK_SOURCE_DIGEST:?Set CAD_LINK_SOURCE_DIGEST with CAD_LINK_SOURCE_ROOT}"
  driver_tree="$source_tree"
fi

export BOOT_LIVE_ROOT="$driver_tree" BOOT_SOURCE_ROOT="$source_tree"
export GUEST_MODE=release GUEST_NAMES=1 SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=prototype
args=()
while IFS= read -r -d '' argument; do
  args+=("$argument")
done < <("$bun" "$here/boot-live.ts" cargo-arguments cad)
[ "${args[0]}" = build ]
args[0]=rustc
flags=(-C link-arg=--threads=1)
if [ "${STRIP_FINAL:-0}" = 1 ]; then
  flags+=(-C strip=symbols)
fi

printf 'Final CAD component, one Cargo job, flags: %s\n' "${flags[*]}"
if [ "${CAD_LINK_PREFLIGHT:-0}" = 1 ]; then
  [[ "${args[1]}" = --manifest-path && -f "${args[2]}" && "${args[2]}" = "$source_tree/"* ]]
  [[ -x "$toolchain/cargo" && -x "$toolchain/rustc" ]]
  [[ -d "$build/cargo/registry" && -d "$build/t/wasm32-wasip2/release" && -d "$build/b/wasm32-wasip2/release" ]]
  printf 'CAD Cargo manifest: %s\nCargo caches: %s/{cargo,t,b}\n' "${args[2]}" "$build"
  exit 0
fi

log_dir="${here%/production}/🗑️generated/boot-live"
mkdir -p "$log_dir"
log=$(mktemp "$log_dir/link-cad.XXXXXXXX")
echo "Compiler log: $log"
if ! (cd "$source_tree" && env PATH="$toolchain:$PATH" CARGO_HOME="$build/cargo" \
  CARGO_BUILD_RUSTC="$toolchain/rustc" CARGO_BUILD_RUSTC_WRAPPER= RUSTC_WRAPPER= \
  CARGO_BUILD_TARGET_DIR="$build/t" CARGO_BUILD_BUILD_DIR="$build/b" \
  CARGO_INCREMENTAL=0 CARGO_TERM_COLOR=never RAYON_NUM_THREADS=1 \
  "$toolchain/cargo" "${args[@]}" -j 1 -- "${flags[@]}") >"$log" 2>&1; then
  tail -20 "$log"
  exit 1
fi
tail -2 "$log"
