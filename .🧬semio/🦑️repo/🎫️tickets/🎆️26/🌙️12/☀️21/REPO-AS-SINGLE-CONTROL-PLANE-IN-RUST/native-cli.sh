#!/bin/sh
set -eu
T=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$T/../../../../../../.." && pwd)
cd "$ROOT"
: "${SEMIO_NATIVE_TARGET:=/private/tmp/claude-501/s/021920679700/scratchpad/native}"
export SEMIO_NATIVE_TARGET SEMIO_LANGUAGE=en CARGO_RESOLVER_LOCKFILE_PATH="$SEMIO_NATIVE_TARGET/lock/Cargo.lock"
mkdir -p "$SEMIO_NATIVE_TARGET/lock"; cp Cargo.lock "$CARGO_RESOLVER_LOCKFILE_PATH"
exec sh "$ROOT/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE-ANDROID-APP-FOR-THE-REPO-DASHBOARD/gateway-native.sh" "$@"
