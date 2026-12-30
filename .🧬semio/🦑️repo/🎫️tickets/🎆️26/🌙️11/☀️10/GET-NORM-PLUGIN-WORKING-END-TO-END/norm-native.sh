#!/bin/sh
# 🛟️ norm-native.sh <norm> test-small|test-large [cargo test arguments…]: the norm runs of norm-frozen-build.sh with plain cargo and rustc, without `repo`, the shared store and the compiler wrapper: the same sync into ~/norm-frozen, the same crates and features, one own build folder (~/norm-native).
# ⚡️ Written while the shared store was away (24 December, 09:12); a component core built more than ten times faster this way.
# 🧹️ Units of the framework stay for the next norm, those of other norms go. 💽️ Ends below 15,000 MB of free disk. 🧵️ JOBS: 3 for test-small, 1 for test-large. 🧠️ test-large starts with 6,000 MB of free memory.
# 🛤️ NORM_NATIVE_OUT: a second build folder, so that two norms are tested at once.
# 🏎️ TEST_OPT_LEVEL (1): the long sweeps over extreme values run several times faster than without optimization.
# 🧊️ NORM_SYNC=off tests the frozen tree as it is (the state of the web cores).
# @see ./norm-frozen-build.sh
set -u
here=$(cd "$(dirname "$0")" && pwd); [ $# -ge 2 ] || { sed -n 's/^# //p' "$0" >&2; exit 2; }
norm=$1; mode=$2; shift 2
tc="$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"; out="${NORM_NATIVE_OUT:-$HOME/norm-native}"; mkdir -p "$out"
[ "${NORM_SYNC:-on}" = off ] || { python3 -I -B "$here/norm-foreign-overlay.py" save "$norm" >/dev/null && python3 -I "$here/norm-frozen-sync.py" sync "$norm" && python3 -I -B "$here/norm-foreign-overlay.py" restore "$norm"; } || exit 2
[ "${NORM_SYNC:-on}" = off ] || python3 -I -B "$here/norm-shared-sync.py" --rs | sed "s/^/[norm-shared] /"
manifest=$(ls -d "$HOME/norm-frozen/✏️s/🔌️plugins/📕️norm/🗿️artifacts/"*"$norm/Cargo.toml"); [ -f "$manifest" ] || { echo "no single workspace for $norm: $manifest" >&2; exit 2; }
CARGO_HOME="$(cd "$here/../../../../../../.." && pwd)/.cache/b/r/m/cargo/home"; export CARGO_HOME
export PATH="$tc:$HOME/.cargo/bin:/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f:/opt/homebrew/bin:/usr/bin:/bin:/usr/sbin:/sbin" RUSTC="$tc/rustc" RUSTC_WRAPPER= CARGO_BUILD_RUSTC="$tc/rustc" CARGO_BUILD_RUSTC_WRAPPER= CARGO_NET_OFFLINE=true CARGO_BUILD_BUILD_DIR="$out/build" CARGO_INCREMENTAL=0 SEMIO_BUILD_MODE=prototype CARGO_PROFILE_DEV_OPT_LEVEL="${TEST_OPT_LEVEL:-1}" CARGO_PROFILE_TEST_OPT_LEVEL="${TEST_OPT_LEVEL:-1}"
cd "$(dirname "$manifest")" || exit 2
"$tc/cargo" metadata --offline --locked --format-version 1 >/dev/null 2>&1 || { "$tc/cargo" update --workspace --offline 2>&1 | tail -2; "$tc/cargo" metadata --offline --locked --format-version 1 >/dev/null || exit 2; }
for d in "$out"/build/debug/build/semio-s-artifact-norm-*; do case "$(basename "$d")" in "semio-s-artifact-norm-$norm"|"semio-s-artifact-norm-$norm-"*|semio-s-artifact-norm-contract*|'semio-s-artifact-norm-*') ;; *) rm -rf "${d:?}";; esac; done
large="semio-s-artifact-norm-$norm semio-s-artifact-norm-$norm-editor semio-s-artifact-norm-$norm-viewer semio-s-artifact-norm-$norm-mutations semio-s-artifact-norm-$norm-examples"
case $mode in
  test-small) jobs=${JOBS:-3}; set -- --workspace --all-targets --no-fail-fast --locked --features semio-framework-value/testkit --exclude "semio-s-artifact-norm-$norm-mut-*" "$@"; for crate in $large; do set -- "$@" --exclude "$crate"; done ;;
  test-large) jobs=${JOBS:-1}; set -- --all-targets --no-fail-fast --locked "$@"; for crate in $large; do set -- "$@" -p "$crate"; done
    while :; do free=$(memory_pressure | tail -1 | grep -oE '[0-9]+'); [ $((16384 * free / 100)) -ge 6000 ] && break; sleep 5; done
    set -- --config "target.aarch64-apple-darwin.runner=['python3','-I','$here/test-split-runner.py']" "$@" ;;
  *) echo "unknown mode $mode" >&2; exit 2 ;;
esac
echo "[native] $norm $mode: start $(date +%T), $(df -m "$HOME" | awk 'END{print $4}') MB free"; began=$(date +%s)
nice -n 5 "$tc/cargo" test -j "$jobs" --target-dir "$out/target" "$@" & pid=$!
trap 'kill -TERM "$pid" 2>/dev/null; exit 143' INT TERM
while kill -0 "$pid" 2>/dev/null; do sleep 5; [ "$(df -m "$HOME" | awk 'END{print $4}')" -ge 15000 ] || { echo "[native] disk below 15,000 MB, ending"; kill -TERM "$pid"; }; done
wait "$pid"; code=$?; echo "[native] $norm $mode: exit $code after $(($(date +%s) - began)) s, $(df -m "$HOME" | awk 'END{print $4}') MB free"; exit "$code"
