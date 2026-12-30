#!/bin/sh
set -eu
ROOT=$(cd "$(dirname "$0")/../../../../../../.." && pwd)
CHANNEL=$(sed -n 's/^channel = "\(.*\)"/\1/p' "$ROOT/rust-toolchain.toml")
BIN=$(dirname "$(rustup which --toolchain "$CHANNEL" cargo)")
export PATH="$BIN:$PATH" RUSTC="$BIN/rustc" RUSTC_WRAPPER= CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
export CARGO_TARGET_DIR="${SEMIO_NATIVE_TARGET:?}" CARGO_BUILD_BUILD_DIR="$SEMIO_NATIVE_TARGET/b"
[ -d "$ROOT/.cache/b/r/m/cargo/home/registry" ] && export CARGO_HOME="${CARGO_HOME:-$ROOT/.cache/b/r/m/cargo/home}"
cd "$ROOT"
mkdir -p "$SEMIO_NATIVE_TARGET"
LOCK="$SEMIO_NATIVE_TARGET/run.lock"
until ln -s $$ "$LOCK" 2>/dev/null; do
  OWNER=$(readlink "$LOCK" || true)
  if [ -n "$OWNER" ] && ! kill -0 "$OWNER" 2>/dev/null; then rm -f "$LOCK"; continue; fi
  echo "waiting for process $OWNER to finish with this build directory"
  sleep 5
done
trap 'rm -f "$LOCK"' EXIT
set -m
"$BIN/cargo" "$@" &
PID=$!
set +m
trap 'kill -INT -$PID 2>/dev/null || true' INT TERM
if [ "$(uname)" = Darwin ]; then
  while kill -0 $PID 2>/dev/null; do
    FREE=$(memory_pressure -Q | sed -n 's/.*percentage: \([0-9]*\)%/\1/p')
    if [ "${FREE:-100}" -lt 25 ]; then echo "memory guard: $FREE% free, stopping"; kill -INT -$PID; break; fi
    sleep 5
  done
fi
STATUS=0
wait $PID || STATUS=$?
while kill -0 $PID 2>/dev/null; do STATUS=0; wait $PID || STATUS=$?; done
exit $STATUS
