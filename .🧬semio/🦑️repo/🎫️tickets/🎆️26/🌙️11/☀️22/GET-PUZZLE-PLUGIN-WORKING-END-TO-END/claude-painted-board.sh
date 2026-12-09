#!/usr/bin/env bash
# 🎨 Build the source-level Puzzle 2D board projection probe as a ticket-local Cargo package and paint every 2D example board with a bound browser package.
# Usage: claude-painted-board.sh <browser-package-dir>
set -eu
ticket=$(cd "$(dirname "$0")" && pwd)
root=$(git -C "$ticket" rev-parse --show-toplevel)
cd "$root"
generated=$ticket/🗑️generated
probe=$generated/painted-probe
toolchain=$root/.cache/b/t/m/r/699c2d5d27a9c904/toolchains/nightly-2026-07-20-x86_64-unknown-linux-gnu/bin
mkdir -p "$probe/src"
cp "$ticket/ui-painted-probe.rs" "$probe/src/main.rs"
cat > "$probe/Cargo.toml" <<EOF
[package]
name = "ui-painted-probe"
version = "0.1.0"
edition = "2021"

[workspace]

[dependencies]
semio-framework-pack-json = { path = "$root/🧰️framework/🔨️modules/🎒️pack/🔤️json/📦️packages/🦀️rust" }
EOF
cp "$root/Cargo.lock" "$probe/Cargo.lock"
(cd "$probe" && SEMIO_UI_BOARD_PROJECTION="$root/✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📸️snapshot/🎲️board-projection/🦀️.rs" \
  CARGO_HOME="$root/.cache/b/r/m/cargo/home" RUSTC="$toolchain/rustc" RUSTC_WRAPPER="" CARGO_TARGET_DIR="$probe/target" \
  repo capacity run --memory=2000 -- "$toolchain/cargo" build --offline --release)
repo capacity run --memory=1500 -- repo tools exec --light node -- "$ticket/current-board-examples.mjs" "$1" "$probe/target/release/ui-painted-probe" "$generated"
