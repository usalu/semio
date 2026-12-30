#!/bin/sh
T=$(cd "$(dirname "$0")" && pwd)
cd "$T/../../../../../../.."
S=/private/tmp/claude-501/s/021920679700/scratchpad
export CARGO_HOME=$S/cargo-home SEMIO_NATIVE_TARGET=$S/native CARGO_RESOLVER_LOCKFILE_PATH=$S/native/lock/Cargo.lock
mkdir -p "$S/native/lock"; cp Cargo.lock "$CARGO_RESOLVER_LOCKFILE_PATH"
for c in "$@"; do
  sh ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE-ANDROID-APP-FOR-THE-REPO-DASHBOARD/gateway-native.sh" test --offline --no-fail-fast -j 2 -p "semio-framework-$c" > "$T/🗑️generated/merge-test-$c.log" 2>&1
  echo "$c exit $?"
done
