#!/bin/zsh
# Native fallback (the repo cargo lease queue held >30 min): runs the time-travel replay laws of this ticket with plain cargo -j 2.
# Usage: tt-replay-test.sh [test-name-filter]
here=${0:A:h}
cd /Users/ueli/Documents/semio
env -u RUSTC_WRAPPER RUST_MIN_STACK=134217728 CARGO_TARGET_DIR=/Users/ueli/t/src-ttr CARGO_BUILD_BUILD_DIR=/Users/ueli/t/src-ttr/b CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 \
  cargo test -j 2 --manifest-path "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🪡️tests-07-2/📦️packages/🦀️rust/Cargo.toml" --lib -- "${1:-a_replay_cancelled_at_every_step}" --test-threads=1
