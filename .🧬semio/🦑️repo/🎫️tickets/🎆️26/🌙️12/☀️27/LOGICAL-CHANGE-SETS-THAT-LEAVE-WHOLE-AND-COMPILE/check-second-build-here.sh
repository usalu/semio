#!/bin/zsh
# usage: zsh check-second-build-here.sh <work folder> <cargo subcommand and args...>
# Compiles the second sync program on the hub by order of the coordinating session (1 January 2027, 07:2x): own target folder, offline, 4 jobs, nice 19, through the host gate. Seals, installs and publishes nothing.
# Always the same work folder: with two source folders and one target folder cargo takes the second for unchanged.
set -u; F=${1:A}; shift; TC=$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin; OUT=$HOME/.local/share/semio/second-build-target
(( $(df -g / | awk 'END{print $4}') >= 28 )) || { echo "less than 28 GB free, not started"; exit 3; }
python3 -I ${0:A:h}/vendor-from-the-store.py "$F" $OUT/vendor || exit 4
cd /Users/ueli/Documents/semio || exit 2
exec repo capacity run --memory=5120 --cpu=4 -- nice -n 19 env CARGO_HOME=$OUT/cargo-home PATH="$TC:$PATH" CARGO_BUILD_RUSTC=$TC/rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=$OUT/t CARGO_BUILD_BUILD_DIR=$OUT/b CARGO_BUILD_JOBS=4 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_NET_OFFLINE=true zsh -c 'cd "$1" && shift && exec "$@"' check "$F" $TC/cargo --config "source.crates-io.replace-with=\"v\"" --config "source.v.directory=\"$OUT/vendor\"" "$@"
