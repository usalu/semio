#!/usr/bin/env bash
# usage: nc.sh <name> <workspace folder> <cargo args...>   native cargo, own target folder, no capacity gate
cd /Users/ueli/Documents/semio; S=/private/tmp/claude-501/s/558858879920/scratchpad; T=$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin; n=$1; m=$2; c=$3; shift 3
export PATH=$T:$PATH SEMIO_LANGUAGE=en CARGO_HOME=$PWD/.cache/b/r/m/cargo/home CARGO_BUILD_RUSTC=$T/rustc CARGO_BUILD_RUSTC_WRAPPER= RUSTC_WRAPPER= CARGO_BUILD_TARGET_DIR=$S/ct/t CARGO_BUILD_BUILD_DIR=$S/ct/b CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_TERM_COLOR=never
$T/cargo $c --manifest-path "$m/Cargo.toml" -j ${J:-4} "$@" > $S/n-$n.log 2>&1; s=$?
echo "native $n exit $s"; LC_ALL=C grep -aE '^error' $S/n-$n.log | sort | uniq -c | sort -nr | head -40 | cut -c1-260; tail -3 $S/n-$n.log | cut -c1-300
