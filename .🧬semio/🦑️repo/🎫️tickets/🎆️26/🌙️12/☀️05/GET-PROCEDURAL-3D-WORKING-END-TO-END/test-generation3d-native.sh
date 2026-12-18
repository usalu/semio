#!/bin/bash
# 🧪️ Runs every generation3d workspace member's tests with the pinned toolchain, bypassing the repo compiler ingress.
set -u
ROOT="$(cd "$(dirname "$0")/../../../../../../.." && pwd)"
W="$ROOT/✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d"
TC="$HOME/.rustup/toolchains/$(sed -n 's/^channel *= *"\(.*\)"/\1/p' "$ROOT/rust-toolchain.toml")-aarch64-apple-darwin/bin"
OUT="${1:-/Volumes/SemioProcCS/agentA}"
cd "$W" || exit 1
ARGS=(); while read -r p; do ARGS+=(-p "$p"); done < <(RUSTC="$TC/rustc" RUSTC_WRAPPER= "$TC/cargo" metadata --offline --no-deps --format-version 1 | python3 -c 'import json,sys;[print(p["name"]) for p in json.load(sys.stdin)["packages"]]' | sort -u | grep -v -x "${EXCLUDE:-}")
RUSTC="$TC/rustc" RUSTC_WRAPPER= CARGO_INCREMENTAL=0 CARGO_TARGET_DIR="$OUT/target" CARGO_BUILD_BUILD_DIR="$OUT/build" nice "$TC/cargo" test --offline -j "${JOBS:-4}" --no-fail-fast "${ARGS[@]}"
