#!/bin/sh
# 🦀️ Checks or tests crates of the tree copy in an own build folder: sh check.sh <check|test|together> <log name> <crate without "semio-framework-">… [-- test filter…]
# `together` builds the tests of all crates in one cargo call and then runs the programs one after another with a time limit (LIMIT, 300 seconds). STAGE=build stops after the build, STAGE=run runs the programs of the last build.
here=$(cd "$(dirname "$0")" && pwd)
S=/private/tmp/claude-501/s/978791244349/scratchpad
C=/private/tmp/claude-501/s/021920679700/scratchpad
[ $# -ge 3 ] || { echo "usage: sh check.sh <check|test|together> <log name> <crate>…"; exit 2; }
mount | grep -q "$C/quiet " || { echo "the quiet image is not mounted"; exit 2; }
free() { df -k /System/Volumes/Data | awk 'END {print $4}'; }
FLOOR="${FLOOR:-14155776}"; PAUSE="${PAUSE:-14470348}"
swap() { sysctl -n vm.swapusage | sed -n "s/.*used = \([0-9]*\).*/\1/p"; }
[ "$(free)" -gt "$FLOOR" ] || { echo "less than $((FLOOR / 1024)) MiB free"; exit 3; }
verb=$1; log="$S/logs/$2.log"; name=$2; shift 2; mkdir -p "$S/logs" "$S/build-home" "$S/capacity" "$S/artifacts"
packages=""; while [ $# -gt 0 ] && [ "$1" != -- ]; do case "$1" in semio-*) packages="$packages -p $1";; *) packages="$packages -p semio-framework-$1";; esac; shift; done
[ "$verb" = check ] && packages="$packages --tests"
cd "$S/tree/${WORK:-.}" || exit 2
bin=$(dirname "$(rustup which --toolchain "$(sed -n 's/^channel = "\(.*\)"/\1/p' "$S/tree/rust-toolchain.toml")" cargo)")
export PATH="$bin:$PATH" RUSTC="$bin/rustc" RUSTC_WRAPPER= CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_NET_OFFLINE=true
export CARGO_HOME="$C/cargo-home" CARGO_TARGET_DIR="$C/quiet/native-run" CARGO_BUILD_BUILD_DIR="$C/quiet/native-run/b"
export SEMIO_RUNTIME_CACHE="${SEMIO_RUNTIME_CACHE:-$HOME/Library/Caches/semio/runtimes}"
export RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}" RUSTUP_AUTO_INSTALL=0 GOTOOLCHAIN=local
export HOME="$S/build-home" SEMIO_HOST_CAPACITY_DIRECTORY="$S/capacity" SEMIO_TEST_ARTIFACT_DIR="${ARTIFACTS:-$S/artifacts}" SEMIO_REPO_SELF_REINSTALL=off SEMIO_REPO_DOWNLOADS=off GIT_CEILING_DIRECTORIES="$S"
out="$log"; build=""
[ "$verb" != together ] || { verb=test; build="--no-run --message-format=json-render-diagnostics"; out="$log.json"; }
if [ "${STAGE:-}" = run ]; then
  [ -s "$out" ] || { echo "no build to run"; exit 2; }
  [ $# -eq 0 ] || shift
  exec python3 -I "$here/run-programs.py" "$out" "$S/logs/$name" --limit "${LIMIT:-300}" --floor "$FLOOR" -- "$@"
fi
: > "$log"; : > "$out"
[ -z "$build" ] || [ $# -eq 0 ] || shift
compile() { "$bin/cargo" "$verb" --offline $([ "$verb" = check ] && echo --keep-going || echo --no-fail-fast) -j "${JOBS:-2}" $packages ${TARGETS:-} "$@" >> "$out" 2>> "$log"; }
set -m
if [ -n "$build" ]; then compile $build & else compile "$@" & fi
pid=$!
set +m
trap 'kill -INT -$pid 2>/dev/null; kill -CONT -$pid 2>/dev/null' INT TERM
begin=$(free); lowest=$begin; quiet=0; memory=100; swapped=$(swap); held=0; pauses=0
while kill -0 $pid 2>/dev/null; do
  now=$(free); [ "$now" -ge "$lowest" ] || lowest=$now
  used=$(df -k "$C/quiet" | awk 'END {print $3}'); [ "$used" -le "$quiet" ] || quiet=$used
  left=$(memory_pressure -Q | sed -n 's/.*percentage: \([0-9]*\)%/\1/p'); [ "$left" -ge "$memory" ] || memory=$left
  used=$(swap); [ "$used" -le "$swapped" ] || swapped=$used
  [ "$used" -le 5000 ] || { echo "stopped: swap $used MiB"; kill -INT -$pid; kill -CONT -$pid; break; }
  [ "$(free)" -gt "$FLOOR" ] || { echo "stopped: less than $((FLOOR / 1024)) MiB free"; kill -INT -$pid; kill -CONT -$pid; break; }
  if [ "$(free)" -lt "$PAUSE" ]; then
    [ "$held" -gt 0 ] || { kill -STOP -$pid; pauses=$((pauses + 1)); echo "paused: less than $((PAUSE / 1024)) MiB free, swap $used MiB"; }
    held=$((held + 1)); [ "$held" -lt 200 ] || { echo "stopped: paused for ten minutes"; kill -INT -$pid; kill -CONT -$pid; break; }
  elif [ "$held" -gt 0 ]; then kill -CONT -$pid; held=0; echo "resumed"; fi
  [ "$(memory_pressure -Q | sed -n 's/.*percentage: \([0-9]*\)%/\1/p')" -ge "${MEMORY:-25}" ] || { echo "stopped: memory below ${MEMORY:-25} %"; kill -INT -$pid; break; }
  sleep 3
done
wait $pid; status=$?
echo "rc=$status"
echo "disk: $((begin / 1048576)) GiB free at the start, lowest $((lowest / 1048576)) GiB; quiet image at most $((quiet / 1024)) MiB used; lowest free memory $memory %; swap at most $swapped MiB; pauses $pauses"
echo "dependency files that name another tree: $(find "$CARGO_TARGET_DIR" -name '*.d' -exec grep -lE '/Users/ueli/Documents/semio/|/021920679700/scratchpad/(tree|copy)' {} + 2>/dev/null | wc -l | tr -d ' ')"
grep -A12 -E "^(error|warning: unused)" "$log" | cut -c1-240 | head -"${LINES_SHOWN:-160}"
grep -E "^test .*FAILED|^test result" "$log"
[ -z "$build" ] || [ "${STAGE:-}" = build ] || [ $status -ne 0 ] || { python3 -I "$here/run-programs.py" "$out" "$S/logs/$name" --limit "${LIMIT:-300}" --floor "$FLOOR" -- "$@" || status=$?; }
du -sh "$CARGO_TARGET_DIR" | cut -f1
exit $status
