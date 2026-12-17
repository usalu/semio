#!/bin/sh
set -eu
generated="$(dirname "$0")/🗑️generated"
export RUSTC="$(command -v rustc)" CARGO_BUILD_RUSTC_WRAPPER=''
export CARGO_TARGET_DIR="$generated/target" CARGO_BUILD_BUILD_DIR="$generated/target/b"
exec cargo build -j 1 --offline -p semio-os-mcp --bin semio-os-mcp
