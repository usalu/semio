#!/bin/sh
# Renders the text card fixtures with real glyphs to SVG and one contact sheet PNG: view.sh
set -eu
HERE=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$HERE/../../../../../../../.." && pwd)
CARD="$ROOT/✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🔨️modules/🃏️card"
OUT="$HERE/../🗑️generated/text-view"
mkdir -p "$OUT"
RUSTC=${RUSTC:-$HOME/.rustup/toolchains/nightly-2026-07-20-$(uname -m | sed s/arm64/aarch64/)-apple-darwin/bin/rustc}
BUN=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
cd "$ROOT"
"$BUN" "$HERE/glyphs.ts" "$ROOT" "$OUT/glyphs.tsv"
"$RUSTC" --edition 2021 -O --crate-name semio_s_artifact_layout_card --crate-type rlib -o "$OUT/libsemio_s_artifact_layout_card.rlib" "$CARD/🦀️.rs"
"$RUSTC" --edition 2021 -O --crate-name semio_s_artifact_layout_card_text --crate-type rlib --extern semio_s_artifact_layout_card="$OUT/libsemio_s_artifact_layout_card.rlib" -o "$OUT/libsemio_s_artifact_layout_card_text.rlib" "$CARD/🧩️extensions/🔤️text/🦀️.rs"
CASES="$CARD/🧩️extensions/🔤️text/🧫️fixtures/🔣️cases.json" "$RUSTC" --edition 2021 -O -o "$OUT/view" -L "$OUT" --extern semio_s_artifact_layout_card="$OUT/libsemio_s_artifact_layout_card.rlib" --extern semio_s_artifact_layout_card_text="$OUT/libsemio_s_artifact_layout_card_text.rlib" "$HERE/view.rs"
"$OUT/view" "$OUT/glyphs.tsv" "$OUT"
"$BUN" "$HERE/sheet.ts" "$OUT"
