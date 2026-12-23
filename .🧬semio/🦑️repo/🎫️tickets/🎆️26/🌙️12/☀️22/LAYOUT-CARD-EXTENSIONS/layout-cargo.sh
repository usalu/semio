#!/bin/sh
# Runs native cargo on the Layout workspace in a frozen clone of the framework, through the capacity queue.
# Layout is synchronised from the live tree once capacity is granted, without its times, so cargo sees every edit; edit Layout live, never in the clone.
# layout-cargo.sh <log-name> check|test -p <crate> ...
# Files in <clone>.overlay replace live ones that another worker has only half delivered; delete them once the live file compiles.
# MANIFEST selects another workspace of the clone (Cargo.toml for framework crates); UNIFY=selected keeps its features to the chosen crates.
set -u
ROOT=$(cd "$(dirname "$0")/../../../../../../.." && pwd)
FROZEN=${FROZEN:-/private/tmp/claude-501/s/133567992844/scratchpad/frozen}
BIN=$HOME/.rustup/toolchains/nightly-2026-07-20-$(uname -m | sed s/arm64/aarch64/)-apple-darwin/bin
LOG="$(cd "$(dirname "$0")" && pwd)/🗑️generated/$1.log"; shift
LAYOUT="✏️s/🔌️plugins/📏️layout"
MANIFEST=${MANIFEST:-$LAYOUT/🗿️artifacts/📏️layout/Cargo.toml}
mkdir -p "$(dirname "$LOG")"; cd "$ROOT" || exit 1
free() { df -g "$ROOT" | awk 'NR==2 {print $4}'; }
[ "$(free)" -ge 12 ] || { echo "disk low: $(free) GiB"; exit 9; }
while [ -z "${REFRESH:-}" ] && [ -e "$FROZEN.refresh" ]; do sleep 5; done
export BIN FROZEN LAYOUT MANIFEST RUSTC_WRAPPER= CARGO_BUILD_RUSTC="$BIN/rustc" CARGO_INCREMENTAL=0 CARGO_RESOLVER_FEATURE_UNIFICATION=${UNIFY:-workspace} CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
repo capacity run --memory=${MEMORY:-1200} --jobs=1 -- sh -c 'rsync -rlpgoD --checksum --delete --exclude=node_modules --exclude=.cache --exclude=target "$LAYOUT/" "$FROZEN/$LAYOUT/" && { [ ! -d "$FROZEN.overlay" ] || rsync -rlpgoD --checksum "$FROZEN.overlay/" "$FROZEN/"; } && cd "$FROZEN" && PATH="$BIN:$PATH" VERB=$1 && shift && exec "$BIN/cargo" "$VERB" -Zfeature-unification -j1 --manifest-path "$MANIFEST" "$@"' cargo "$@" > "$LOG" 2>&1 &
PID=$!
while kill -0 $PID 2>/dev/null; do [ "$(free)" -ge 8 ] || { echo "stopped: disk $(free) GiB"; kill $PID; }; sleep 5; done
wait $PID; CODE=$?
grep -E '^test result|^test .*FAILED|panicked at' "$LOG" | cut -c1-220 | head -40
grep -E '^error' -A12 "$LOG" | cut -c1-240 | head -${N:-70}
echo "exit $CODE, free $(free) GiB, log $LOG"
