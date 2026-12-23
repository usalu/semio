#!/bin/sh
# Compiles and tests the card contract and the named kinds with rustc alone: card-tests.sh [kind-folder ...]
# A kind that depends on framework crates runs through cargo instead, as a throwaway package outside the repo.
set -eu
RUSTC=${RUSTC:-$HOME/.rustup/toolchains/nightly-2026-07-20-$(uname -m | sed s/arm64/aarch64/)-apple-darwin/bin/rustc}
ROOT=$(cd "$(dirname "$0")/../../../../../../.." && pwd)
CARD="$ROOT/✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🔨️modules/🃏️card"
OUT=${OUT:-$(mktemp -d)}
export SEMIO_CARD_SVG=${SEMIO_CARD_SVG:-$OUT}
N=semio_s_artifact_layout_card
"$RUSTC" --edition 2021 -O --crate-name $N --crate-type rlib -o "$OUT/lib$N.rlib" "$CARD/🦀️.rs"
"$RUSTC" --edition 2021 -O --crate-name card_tests --test -o "$OUT/card" "$CARD/🦀️.rs" && "$OUT/card" -q
for kind in "$@"; do
  PKG="$CARD/🧩️extensions/$kind/📦️packages/🦀️rust"
  if grep -q '🧰️framework' "$PKG/Cargo.toml" 2>/dev/null; then
    mkdir -p "$OUT/$kind"
    {
      printf '[workspace]\n[package]\nname = "card-kind-tests"\nversion = "0.0.0"\nedition = "2021"\n'
      printf '[lib]\npath = "%s"\n[profile.test]\nopt-level = 1\ndebug = 0\n[dependencies]\n' "$CARD/🧩️extensions/$kind/🦀️.rs"
      sed -n '/^\[dependencies\]/,$p' "$PKG/Cargo.toml" | sed '1d' | sed "s|path = \"|path = \"$PKG/|"
    } > "$OUT/$kind/Cargo.toml"
    (cd "$OUT/$kind" && RUSTC="$RUSTC" CARGO_TARGET_DIR="${CARD_TARGET:-${TMPDIR:-/tmp}/semio-card-tests}" "$(dirname "$RUSTC")/cargo" test -q -j "${CARD_JOBS:-4}" --lib)
  else
    "$RUSTC" --edition 2021 -O --crate-name kind_tests --test --extern $N="$OUT/lib$N.rlib" -L "$OUT" -o "$OUT/kind" "$CARD/🧩️extensions/$kind/🦀️.rs" && "$OUT/kind" -q
  fi
done
echo "svg: $SEMIO_CARD_SVG"
