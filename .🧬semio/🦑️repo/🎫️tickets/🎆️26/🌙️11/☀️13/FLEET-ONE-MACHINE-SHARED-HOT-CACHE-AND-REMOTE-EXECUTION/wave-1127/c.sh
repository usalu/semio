#!/bin/zsh
export RUSTUP_TOOLCHAIN=nightly-2026-07-20
cd /Users/ueli/semio-wave-sp/1206/KD1/rc
c(){ n=$1; shift; mkdir -p o-$n; rustc --edition=2024 --crate-name c lib.rs --crate-type rlib --emit=dep-info,metadata,link --remap-path-prefix=$PWD=. --remap-path-scope=all --out-dir o-$n -C metadata=m -C extra-filename=-m -C embed-bitcode=no -C codegen-units=256 "$@" 2>&1 | head -3; echo "$n: rlib $(shasum -a 256 o-$n/libc-m.rlib | cut -c1-12) rmeta $(shasum -a 256 o-$n/libc-m.rmeta | cut -c1-12) size $(stat -f %z o-$n/libc-m.rlib)"; }
c base1; c base2; c lto -C lto=off; c strip -C strip=debuginfo; c lto2 -C lto=off
