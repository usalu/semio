#!/bin/sh
# Runs native cargo on the stdio semio workspace in the frozen clone of the framework, through the capacity queue.
# The drawing subset is copied from the live tree before every run; edit it live, never in the clone.
# stdio-cargo.sh <log-name> check|test -p <crate> ...
# SEMIO=<workspace folder> DRAWING=<folder to copy> run another plugin workspace the same way (gis, raster).
set -u
ROOT=$(cd "$(dirname "$0")/../../../../../../.." && pwd)
FROZEN=${FROZEN:-/private/tmp/claude-501/s/133567992844/scratchpad/frozen}
BIN=$HOME/.rustup/toolchains/nightly-2026-07-20-$(uname -m | sed s/arm64/aarch64/)-apple-darwin/bin
LOG="$(cd "$(dirname "$0")" && pwd)/🗑️generated/$1.log"; shift
SEMIO=${SEMIO:-"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio"}
DRAWING=${DRAWING:-"$SEMIO/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing"}
mkdir -p "$(dirname "$LOG")"; cd "$ROOT" || exit 1
free() { df -g "$ROOT" | awk 'NR==2 {print $4}'; }
[ "$(free)" -ge 12 ] || { echo "disk low: $(free) GiB"; exit 9; }
while [ -e "$FROZEN.refresh" ]; do sleep 5; done
rsync -rlpgoD --checksum --delete --exclude=node_modules --exclude=.cache --exclude=target "$DRAWING/" "$FROZEN/$DRAWING/"
# Clone only: the frozen store fixture behind these testkit features does not compile, and no drawing codec test uses them.
for toml in "$FROZEN/$DRAWING"/🚪️io/📤️export/📦️packages/🦀️rust/Cargo.toml "$FROZEN/$DRAWING"/🚪️io/📥️import/📦️packages/🦀️rust/Cargo.toml; do
  sed -i '' -E '/^semio-(os-kernel|plugin) = .*features = \["(protocol-laws|artifact-app-testing)/d' "$toml"
done
export BIN FROZEN SEMIO RUSTC_WRAPPER= CARGO_BUILD_RUSTC="$BIN/rustc" CARGO_INCREMENTAL=0 CARGO_RESOLVER_FEATURE_UNIFICATION=selected CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
repo capacity run --memory=${MEMORY:-1200} --jobs=1 -- sh -c 'cd "$FROZEN" && PATH="$BIN:$PATH" VERB=$1 && shift && exec "$BIN/cargo" "$VERB" -Zfeature-unification -j1 --manifest-path "$SEMIO/Cargo.toml" "$@"' cargo "$@" > "$LOG" 2>&1 &
PID=$!
while kill -0 $PID 2>/dev/null; do [ "$(free)" -ge 8 ] || { echo "stopped: disk $(free) GiB"; kill $PID; }; sleep 5; done
wait $PID; CODE=$?
grep -E '^test result|^test .*FAILED|panicked at' "$LOG" | cut -c1-220 | head -40
grep -E '^error' -A12 "$LOG" | cut -c1-240 | head -${N:-70}
echo "exit $CODE, free $(free) GiB, log $LOG"
