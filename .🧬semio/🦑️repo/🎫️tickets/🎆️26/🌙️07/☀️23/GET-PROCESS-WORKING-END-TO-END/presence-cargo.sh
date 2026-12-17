#!/bin/zsh
# 👥️ Native cargo for the process3d presence tests (repo layer unavailable): one cargo, 2 jobs, the shared native-tests target dir. Usage: ./presence-cargo.sh [cargo test args]; log: 🗑️generated/mu-presence.txt
T=${0:A:h}; R=${T:h:h:h:h:h:h:h}; G=$T/🗑️generated; mkdir -p $G
E=$R/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor
cd "$E/👥️presence/📦️packages/🦀️rust" || exit 1
export SEMIO_LANGUAGE=en RUST_MIN_STACK=67108864 RUST_TEST_THREADS=1
CARGO_BUILD_RUSTC=$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc CARGO_BUILD_RUSTC_WRAPPER="$T/native-acceptance-rustc.sh" CARGO_TARGET_DIR=$G/native-tests/target CARGO_BUILD_BUILD_DIR=$G/native-tests/build CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=off SEMIO_BUILD_PARALLEL=2 "$T/hub-cargo.sh" test --test process3d_presence "$@" > $G/mu-presence.txt 2>&1
echo "presence status=$? $(date +%T)" >> $G/mu-status.txt
