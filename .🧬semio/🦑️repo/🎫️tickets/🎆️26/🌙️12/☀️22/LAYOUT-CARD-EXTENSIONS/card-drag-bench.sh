#!/bin/sh
# Card drag benchmark with rustc alone: card-drag-bench.sh [card-host-folder ...]; a folder without begin_pass is measured as "before".
set -eu
RUSTC=${RUSTC:-$HOME/.rustup/toolchains/nightly-2026-07-20-$(uname -m | sed s/arm64/aarch64/)-apple-darwin/bin/rustc}
T=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$T/../../../../../../.." && pwd)
L="$ROOT/✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout"
CARD="$L/🔨️modules/🃏️card"
[ $# -gt 0 ] || set -- "$L/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🃏️card-host"
OUT=${OUT:-$(mktemp -d)}
N=semio_s_artifact_layout_card
rlib() { "$RUSTC" --edition 2021 -O --crate-name "$1" --crate-type rlib -o "$OUT/lib$1.rlib" -L "$OUT" $3 "$2"; }
rlib $N "$CARD/🦀️.rs" ""
rlib ${N}_shape "$CARD/🧩️extensions/🔷️shape/🦀️.rs" "--extern $N=$OUT/lib$N.rlib"
printf '%s\n' "//! 🪆️ A shape-only registry." "pub fn entry(kind: &str) -> Option<&'static ${N}::CardEntry> {" "    (kind == \"shape\").then_some(&${N}_shape::ENTRY)" "}" > "$OUT/registry.rs"
rlib ${N}_registry "$OUT/registry.rs" "--extern $N=$OUT/lib$N.rlib --extern ${N}_shape=$OUT/lib${N}_shape.rlib"
for host in "$@"; do
  rlib card_host "$host/🦀️.rs" "--extern $N=$OUT/lib$N.rlib --extern ${N}_registry=$OUT/lib${N}_registry.rlib"
  cfg=""
  grep -q "fn begin_pass" "$host/🦀️.rs" && cfg="--cfg after"
  if [ -n "$cfg" ]; then echo after; else echo before; fi
  "$RUSTC" --edition 2021 -O $cfg --check-cfg 'cfg(after)' --crate-name bench -o "$OUT/bench" -L "$OUT" --extern card_host="$OUT/libcard_host.rlib" --extern ${N}_registry="$OUT/lib${N}_registry.rlib" "$T/card-drag-bench.rs"
  "$OUT/bench"
done
