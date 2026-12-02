#!/bin/sh
# 🦀️ Builds the cad closure components (wasm32-wasip2, prototype profile) with plain cargo into /Users/ueli/t/cad-wasm (-j 4) and exports each final into 🗑️generated/native-wasm.
# Usage: [WASM_MB=grant] [ONLY="pkg ..."] [ONLY_HUB=1] native-wasm-build.sh   (run from anywhere)
# @see ./native-profile.toml
# @see ../../../🌙️09/☀️01/SOURCING-END-TO-END/native-wasm-build.sh
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
root=$(CDPATH= cd -- "$here/../../../../../../.." && pwd)
tgt=/Users/ueli/t/cad-wasm
jobs=${WASM_JOBS:-3}
command=rustc
set -- --
link_flags=$(repo tools exec --light python -- - "$root/.cargo/config.toml" <<'CARGO_FLAGS'
import pathlib
import sys
import tomllib

flags = tomllib.loads(pathlib.Path(sys.argv[1]).read_text())["target"]["wasm32-wasip2"]["rustflags"]
for argument in flags:
    if argument.startswith("link-arg="):
        print(argument)
CARGO_FLAGS
)
[ -n "$link_flags" ]
while IFS= read -r link_flag; do
  set -- "$@" -C "$link_flag"
done <<FLAGS
$link_flags
FLAGS
if [ -n "${WASM_LINK_JOBS:-}" ]; then
  set -- "$@" -C "link-arg=--threads=$WASM_LINK_JOBS"
fi
ext="✏️s/🔌️plugins/📐️cad/🧩️extensions"
for m in "🌎️hub/Cargo.toml:semio-hub-cad-component" \
  "$ext/🏢️aec-building/Cargo.toml:semio-s-plugin-cad-aec-building-component" \
  "$ext/📐️spatial-shape/Cargo.toml:semio-s-plugin-cad-spatial-shape-component" \
  "$ext/🏛️aec-building-structure/Cargo.toml:semio-s-plugin-cad-aec-structure-component" \
  "$ext/🔥️aec-building-energy/Cargo.toml:semio-s-plugin-cad-aec-energy-component"; do
  manifest=${m%%:*}; pkg=${m#*:}
  case " ${ONLY:-$pkg} " in *" $pkg "*) ;; *) continue ;; esac
  [ -n "${ONLY_HUB:-}" ] && [ "$pkg" != semio-hub-cad-component ] && continue
  echo "== $pkg"
  mkdir -p "$here/🗑️generated/native-wasm"
  (cd "$root" && env -u RUSTC_WRAPPER CARGO_TARGET_DIR=$tgt CARGO_BUILD_BUILD_DIR=$tgt/b CARGO_BUILD_RUSTC=/Users/ueli/t/cad-bin/rustc-bound CARGO_BUILD_RUSTC_WRAPPER= CARGO_INCREMENTAL=0 SEMIO_BUILD_MODE=prototype \
    sh "$here/admit.sh" "${WASM_MB:-6144}" "$jobs" cargo "$command" -j "$jobs" --config "$here/native-profile.toml" --config "$root/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧵️plain-cargo/⚙️.toml" --profile prototype --manifest-path "$manifest" -p "$pkg" --lib --target wasm32-wasip2 "$@") > "$here/🗑️generated/native-wasm-$pkg.log" 2>&1 || { tail -30 "$here/🗑️generated/native-wasm-$pkg.log" >&2; exit 1; }
  base=$(printf %s "$pkg" | tr - _)
  cp "$tgt/wasm32-wasip2/prototype/$base.wasm" "$here/🗑️generated/native-wasm/$base.wasm"
  echo "exported $base.wasm ($(wc -c < "$tgt/wasm32-wasip2/prototype/$base.wasm") bytes)"
done
