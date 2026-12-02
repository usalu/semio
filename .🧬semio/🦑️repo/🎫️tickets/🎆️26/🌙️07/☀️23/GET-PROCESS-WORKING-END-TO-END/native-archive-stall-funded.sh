#!/bin/zsh
T=${0:A:h}
G="$T/🗑️generated"
R=${SEMIO_ROOT:?}
V=d1202-native-archive-stall-funded
[[ -s "$G/$V.claim" && ! -e "$G/$V.status" && ! -e "$G/$V.txt" ]] || exit 1
trap 'rc=$?; print -r -- "$rc" > "$G/$V.status"' EXIT
until [[ -s "$G/d1202-native-archive-pages-funded.status" ]]; do sleep 8; done
export SEMIO_LANGUAGE=en SEMIO_SCHEDULER_DIRECTORY="$G/native-acceptance-scheduler" CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER="$T/native-acceptance-rustc.sh" CARGO_TARGET_DIR="$G/native-tests/target" CARGO_BUILD_BUILD_DIR="$G/native-tests/build" CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=off RUST_MIN_STACK=67108864 RUST_TEST_THREADS=1
P="$R/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"
cd "$P/⚛️reactor/🏃️runtime/📦️instances/📦️packages/🦀️rust" || exit 1
repo capacity run --memory=2560 --cpu=1 -- "$T/hub-cargo.sh" test --lib -- underfunded_result_pages_do_not_hide_permanent_or_funded_stalls close_progress_yields_without_publishing_a_checkpoint > "$G/$V.txt" 2>&1 || exit $?
rg -q '^test .+underfunded_result_pages_do_not_hide_permanent_or_funded_stalls \.\.\. ok' "$G/$V.txt" && rg -q '^test .+close_progress_yields_without_publishing_a_checkpoint \.\.\. ok' "$G/$V.txt" && rg -q '^test result: ok\. 2 passed; 0 failed' "$G/$V.txt"
