#!/bin/sh
# 🏗️ site-build.sh <cores folder> [--only norm-energy] [--force] [step…|next|status]: builds the publishable norms site inside ~/norms-web from linked component cores, one booked step at a time, without the build graph.
# 🗒️ Steps in order: preflight, transpiler, surface, editor, graph (the three engines), fonts, modules, registry, bundle, assemble, check. No step argument runs the next pending one. A finished step leaves a stamp under ~/norms-web/.out/norms/steps and is skipped until --force or an earlier step runs again.
# 🔁️ The transpiler step needs no compile: the installed jco carries the same generator as the native twin, whose crates are not on this machine.
# 📦️ <cores folder> holds semio_hub_<component>_component.wasm files of cargo rustc --crate-type cdylib for wasm32-wasip2, linked from the sources of the tree's state.
# 🧠️ SITE_MEMORY overrides the booked MB of a step; Repo scripts run through site-run.ts, which gives them the parent envelope their frozen entry points demand. Everything is written inside the tree; downloads are switched off.
# @see ./static-site-plan-2026-12-24.md
set -eu
here=$(cd "$(dirname "$0")" && pwd)
live=$(cd "$here/../../../../../../.." && pwd)
tree=${SITE_TREE:-$HOME/norms-web}
[ $# -gt 0 ] || { sed -n 2,6p "$0"; exit 2; }
cores=$(cd "$1" && pwd) || exit 2
shift
only= force= steps=
while [ $# -gt 0 ]; do case $1 in --only) only=$2; shift 2 ;; --force) force=1; shift ;; *) steps="$steps $1"; shift ;; esac; done
all="preflight transpiler surface editor graph fonts modules registry bundle assemble check"
bun=$(ls "$live"/.cache/b/t/m/bun/*/bun 2>/dev/null | head -1)
wasm_opt=$(ls "$live"/.cache/b/t/m/binaryen/*/*/bin/wasm-opt 2>/dev/null | head -1)
[ -d "$tree/.out" ] || { echo "no site tree: run site-tree.sh first" >&2; exit 2; }
[ -x "$bun" ] || { echo "no bun below $live/.cache/b/t/m/bun" >&2; exit 2; }
stamps="$tree/.out/norms/steps${only:+-$only}"
mkdir -p "$stamps"
export SEMIO_BUILD_MODE=release SEMIO_OFFLOAD=never SEMIO_OFFLOAD_FLEET_FIRST=off SEMIO_FLEET_FETCH=off SEMIO_REMOTE_CACHE_UPLOAD=false SEMIO_UNIT_CACHE_REMOTE=off SEMIO_REPO_SELF_REINSTALL=off CARGO_NET_OFFLINE=true
cargo_home="${NORM_CARGO_HOME:-$live/.cache/b/r/m/cargo/home}"
export CARGO_HOME="$cargo_home" SEMIO_TOOL_WASM_BINDGEN="$cargo_home/bin/wasm-bindgen"
export CARGO_BUILD_JOBS=${SITE_JOBS:-2}
export SEMIO_NATIVE_TRANSPILE_BIN="$tree/.out/norms/jco-transpile.sh"
export SEMIO_NORMS_ONLY="$only" SEMIO_WASM_OPT_BIN="$wasm_opt" PATH="$(dirname "$bun"):$cargo_home/bin:$PATH"
# 🛟️ No step calls `repo`: the shared store is away and every such call hangs. The first argument is the MB a step is expected to need.
booked() { directory=$2; shift 2; (cd "$tree/$directory" && SEMIO_WORKSPACE_ROOT="$tree" nice -n 5 "$@"); }
script() { booked "$1" "$2" "$bun" "$here/site-run.ts" "./$3" "$4"; }
size() { [ ! -e "$tree/$1" ] || echo "[site-build] size $(du -sh "$tree/$1" | cut -f1)  $1"; }
norms='🏢️semio-tech/📕️norms'
tc_bin="$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"

preflight() {
  [ -f "$tree/$norms/📜️script.ts" ] || { echo "the product is not in the tree: run site-tree.sh" >&2; return 1; }
  for file in "$cores"/*.wasm; do [ -f "$file" ] || { echo "no .wasm in $cores" >&2; return 1; }; echo "[site-build] core $(du -h "$file" | cut -f1)  $(basename "$file")"; done
  echo "[site-build] bun $bun"; echo "[site-build] wasm-opt ${wasm_opt:-MISSING}"; node --version
  "$SEMIO_TOOL_WASM_BINDGEN" --version; wasm-pack --version
  echo "[site-build] free $(df -g "$HOME" | awk 'END{print $4}') GB"
}
transpiler() {
  printf '#!/bin/sh
exec python3 -I "%s" "$(dirname "$0")/../../node_modules/@bytecodealliance/jco/dist/jco.js" "$@"
' "$here/site-transpile.py" > "$SEMIO_NATIVE_TRANSPILE_BIN"
  chmod +x "$SEMIO_NATIVE_TRANSPILE_BIN"; "$SEMIO_NATIVE_TRANSPILE_BIN" --version
}
engine() { SITE_TREE="$tree" sh "$here/site-engine-native.sh" "$1"; }
surface() { engine surface; }
editor() { engine editor; }
graph() { engine graph; }
fonts() { engine fonts; }
modules() { booked 6000 "$norms" "$bun" ./📜️script.ts modules "$cores"; size .cache/b/p/m/browser/release; }
registry() { script 2000 '✏️s/🧑‍💻dev' 🧩️catalog/📣️publication/📜️script.ts generate; }
bundle() { export SEMIO_VITE_CACHE_DIRECTORY="$tree/.cache/b/p/m/vite-norms"; mkdir -p "$SEMIO_VITE_CACHE_DIRECTORY"; booked 6000 "$norms" "$bun" ./📜️script.ts bundle; size .out/norms/bundle; }
assemble() { SEMIO_BUILD_MODE=release "$bun" "$here/site-publish-engine.ts" canvas; booked 2000 "$norms" env CARGO="$tc_bin/cargo" RUSTC="$tc_bin/rustc" CARGO_BUILD_RUSTC="$tc_bin/rustc" RUSTC_WRAPPER= CARGO_BUILD_RUSTC_WRAPPER= SEMIO_NORMS_CORE_WORKSPACE="${SITE_CORE_WORKSPACE:-$HOME/norm-frozen/🌎️hub}" "$bun" ./📜️script.ts assemble; size .out/norms/site; }
check() { booked 1000 "$norms" "$bun" ./📜️script.ts check; size .out/norms/site; }

if [ "$steps" = " status" ]; then for step in $all; do [ -f "$stamps/$step" ] && echo "done    $step" || echo "pending $step"; done; exit 0; fi
if [ -z "$steps" ] || [ "$steps" = " next" ]; then steps=; for step in $all; do [ -f "$stamps/$step" ] || { steps=$step; break; }; done; fi
[ -n "$steps" ] || { echo "[site-build] every step is done: $tree/.out/norms/site"; exit 0; }
for step in $steps; do
  case " $all " in *" $step "*) ;; *) echo "unknown step $step" >&2; exit 2 ;; esac
  if [ -f "$stamps/$step" ] && [ -z "$force" ]; then echo "[site-build] $step: done, skipped"; continue; fi
  later=; for name in $all; do [ "$name" != "$step" ] || later=1; [ -z "$later" ] || rm -f "${stamps:?}/${name:?}"; done
  echo "[site-build] $step: start $(date +%T)"
  began=$(date +%s)
  "$step"
  date > "$stamps/$step"
  echo "[site-build] $step: passed in $(($(date +%s) - began)) s"
done
