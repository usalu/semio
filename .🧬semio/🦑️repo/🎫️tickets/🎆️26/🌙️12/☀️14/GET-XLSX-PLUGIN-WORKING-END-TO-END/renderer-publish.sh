#!/bin/zsh
set -euo pipefail
T=${0:A:h}
R=${T%%/.🧬semio/*}
TOOLCHAIN=(~/.rustup/toolchains/nightly-*/bin(N))
[[ ${#TOOLCHAIN} == 1 ]] || { print -u2 'Expected one nightly toolchain'; exit 1; }
export PATH="$TOOLCHAIN[1]:$R/.cache/b/r/m/cargo/home/bin:$PATH" CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER=
cd "$R"
exec "$R/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun" "$T/renderer-publisher.ts"
