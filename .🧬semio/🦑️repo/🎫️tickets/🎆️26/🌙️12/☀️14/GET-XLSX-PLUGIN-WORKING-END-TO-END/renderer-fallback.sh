#!/bin/zsh
set -euo pipefail
T=${0:A:h}
R=${T%%/.🧬semio/*}
G=$T/🗑️generated/renderer
PACK=$R/.cache/b/r/m/cargo/home/bin/wasm-pack
BUN=$R/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
if [[ ${1:-} != --admitted ]]; then
  mkdir -p "$G"
  exec env SLOTS=${SLOTS:-1} MIN_DISK_GIB=${MIN_DISK_GIB:-18} MIN_MEM_PCT=${MIN_MEM_PCT:-30} ABORT_DISK_GIB=${ABORT_DISK_GIB:-14} "$T/resource-guard.sh" zsh "$0" --admitted "$@"
fi
shift
mkdir -p "$G"
TOOLCHAIN=(~/.rustup/toolchains/nightly-*/bin(N))
[[ ${#TOOLCHAIN} == 1 ]] || { print -u2 'Expected one nightly toolchain'; exit 1; }
export PATH="$TOOLCHAIN[1]:$R/.cache/b/r/m/cargo/home/bin:$PATH" CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR="$R/.cache/b/tmp/xlsx-renderer/target" CARGO_BUILD_BUILD_DIR="$R/.cache/b/tmp/xlsx-renderer/build" CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0
[[ -x "$PACK" && -x "$BUN" ]] || { print -u2 'Required cached tools absent'; exit 1; }
cd "$R"
{ rustc --version; cargo --version; "$PACK" --version; wasm-bindgen --version; } > "$G/tool-versions.txt"
build() {
  local base=$1 comp=$2 out="$G/out-$1" proof="$G/$1.sha256" f
  "$BUN" "$T/renderer-source-proof.ts" "$base" > "$G/$base.before.sha256"
  rm -rf "$out"
  ( cd "$R/$comp" && "$PACK" build --mode no-install --dev --target web --out-dir "$out" --out-name "$base" --no-pack --no-opt -- --locked --manifest-path "$R/$comp/Cargo.toml" --target wasm32-unknown-unknown ) > "$G/$base.log" 2>&1
  for f in "$base.js" "${base}_bg.wasm" "$base.d.ts" "${base}_bg.wasm.d.ts"; do [[ -s "$out/$f" ]] || { print -u2 "missing $out/$f"; return 1; }; done
  ( cd "$out" && shasum -a 256 "$base.js" "${base}_bg.wasm" "$base.d.ts" "${base}_bg.wasm.d.ts" ) > "$G/$base.outputs.sha256"
  "$BUN" "$T/renderer-source-proof.ts" "$base" > "$G/$base.after.sha256"
  cmp -s "$G/$base.before.sha256" "$G/$base.after.sha256" || { print -u2 'Source changed during build'; return 1; }
  cp "$G/$base.before.sha256" "$proof"
}
typeset -A component_paths=(
  framework_surface '🧰️framework/🔨️modules/🗺️surface/🧩️component/📦️packages/🦀️rust'
  framework_editor '🧰️framework/🔨️modules/✍️editor/🧩️component/📦️packages/🦀️rust'
  framework_os_node_graph '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🧩️component/📦️packages/🦀️rust'
)
if (( $# == 0 )); then
  set -- framework_surface framework_editor framework_os_node_graph
fi
for base in "$@"; do
  [[ -n ${component_paths[$base]:-} ]] || { print -u2 "Unknown renderer $base"; exit 1; }
  build "$base" "${component_paths[$base]}"
done
print 'Selected renderer packages verified.'
