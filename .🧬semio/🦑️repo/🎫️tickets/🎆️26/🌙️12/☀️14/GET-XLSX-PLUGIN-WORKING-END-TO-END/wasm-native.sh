#!/bin/zsh
# 🧩️ Native build of WebAssembly components for the XLSX pane from an overlay, under resource-guard.sh (one job on this host). The Hub lock file is resolved offline inside the overlay. Usage: wasm-native.sh <overlay> [package...]   Default package: the Office XLSX prototype component.   Env: JOBS=3, OWN=<build folder name>
set -u
T=${0:A:h}; root=/Users/ueli/Documents/semio; overlay=$1; shift; out="$T/🗑️generated/pane"; own=$root/.cache/b/tmp/${OWN:-xlsx-merged-wasm}; mkdir -p "$out"
packages=(${@:-semio-hub-stdio-office-xlsx-prototype-component}); args=(); for p in $packages; do args+=(-p $p); done
tools=$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin
export PATH="$tools:$PATH" CARGO_HOME=$root/.cache/b/tmp/xlsx-cargo-home CARGO_BUILD_RUSTC=$tools/rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=$own/target CARGO_BUILD_BUILD_DIR=$own/build SEMIO_LANGUAGE=en SEMIO_WORKSPACE_ROOT=$root SEMIO_BUILD_MODE=prototype
echo "SUITE wasm START $(date +%T) native" | tee -a "$T/🗑️generated/laws-status.txt"
cd "$overlay/🌎️hub/🧩️compositions/🗄️stdio/📦️packages/🦀️rust" || exit 2
SLOTS=${SLOTS:-2} MIN_DISK_GIB=${MIN_DISK_GIB:-15} MIN_MEM_PCT=30 ABORT_DISK_GIB=${ABORT_DISK_GIB:-12} "$T/resource-guard.sh" $tools/cargo build -j ${JOBS:-3} --offline --keep-going $args --lib --target wasm32-wasip2 \
  --config 'profile.dev.opt-level="s"' --config 'profile.dev.codegen-units=16' --config 'profile.dev.lto="off"' --config 'profile.dev.incremental=false' --config 'profile.dev.debug=0' --config "profile.dev.strip=\"${CARGO_PROFILE_DEV_STRIP:-symbols}\"" > "$out/wasm-native.log" 2>&1
code=$?
echo "SUITE wasm EXIT $code $(date +%T)" | tee -a "$T/🗑️generated/laws-status.txt"
grep -A8 -E '^error' "$out/wasm-native.log" | cut -c1-300 | head -60
find $own/target -name '*.wasm' -path '*debug/semio*' -exec ls -la {} +
exit $code
