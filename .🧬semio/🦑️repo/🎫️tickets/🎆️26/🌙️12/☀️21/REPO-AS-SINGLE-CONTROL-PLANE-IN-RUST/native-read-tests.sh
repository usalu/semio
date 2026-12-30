#!/bin/sh
T=$(cd "$(dirname "$0")" && pwd)
cd "$T/../../../../../../.."
S=/private/tmp/claude-501/s/021920679700/scratchpad
export CARGO_HOME=$S/cargo-home SEMIO_NATIVE_TARGET=$S/native CARGO_RESOLVER_LOCKFILE_PATH=$S/native/lock-read/Cargo.lock SEMIO_TEST_ARTIFACT_DIR=$S/native/artifacts
mkdir -p "$S/native/lock-read" "$SEMIO_TEST_ARTIFACT_DIR"; cp Cargo.lock "$CARGO_RESOLVER_LOCKFILE_PATH"
log=$1; shift
verb=$1; shift
packages=""
for c in "$@"; do packages="$packages -p semio-framework-$c"; done
sh ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE-ANDROID-APP-FOR-THE-REPO-DASHBOARD/gateway-native.sh" $verb --offline -j 2 $packages > "$T/🗑️generated/$log.log" 2>&1
echo "$log exit $?"; grep -E "memory guard|^error|test result|warning: unused|panicked" "$T/🗑️generated/$log.log" | head -60
