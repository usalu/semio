#!/bin/sh
# Compiles and tests the card host with rustc alone; SEMIO_CARD_SVG keeps the oracle inputs.
set -eu
RUSTC=${RUSTC:-$HOME/.rustup/toolchains/nightly-2026-07-20-$(uname -m | sed s/arm64/aarch64/)-apple-darwin/bin/rustc}
ROOT=$(cd "$(dirname "$0")/../../../../../../.." && pwd)
L="$ROOT/✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout"
CARD="$L/🔨️modules/🃏️card"
HOST="$L/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🃏️card-host"
OUT=${OUT:-$(mktemp -d)}
export SEMIO_CARD_SVG=${SEMIO_CARD_SVG:-$OUT}
N=semio_s_artifact_layout_card
rlib() { "$RUSTC" --edition 2021 -O --crate-name "$1" --crate-type rlib -o "$OUT/lib$1.rlib" -L "$OUT" $3 "$2"; }
rlib $N "$CARD/🦀️.rs" ""
rlib ${N}_shape "$CARD/🧩️extensions/🔷️shape/🦀️.rs" "--extern $N=$OUT/lib$N.rlib"
printf '%s\n' "//! 🪆️ A shape-only registry: the other kinds need the framework workspace." "pub fn entry(kind: &str) -> Option<&'static ${N}::CardEntry> {" "    (kind == \"shape\").then_some(&${N}_shape::ENTRY)" "}" > "$OUT/registry.rs"
rlib ${N}_registry "$OUT/registry.rs" "--extern $N=$OUT/lib$N.rlib --extern ${N}_shape=$OUT/lib${N}_shape.rlib"
"$RUSTC" --edition 2021 -O --crate-name host_tests --test -o "$OUT/host" -L "$OUT" --extern $N="$OUT/lib$N.rlib" --extern ${N}_registry="$OUT/lib${N}_registry.rlib" "$HOST/🦀️.rs"
"$OUT/host" -q
echo "out: $SEMIO_CARD_SVG"
