#!/bin/sh
# 🌎️ Check or test of hub crates of the frozen copy ~/.rb/rm through the ticket queue and target dir. Restores the hub lock file and stops below 2.5 GB free disk.
# Usage (repo root): sh <this file> check|test <cargo arguments>
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
[ -n "$SEMIO_TICKET_BUILD_LOCKED" ] || { SEMIO_TICKET_BUILD_LOCKED=1 exec /usr/bin/lockf -k "$T/🗑️generated/build.lock" sh "$0" "$@"; }
command=$1
shift
lock="$HOME/.rb/rm/🌎️hub/Cargo.lock"
cp "$lock" "$T/🗑️generated/hub.lock.before"
SEMIO_UNIT_CACHE_REMOTE=off CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}" SEMIO_REPO_SELF_REINSTALL=off sh "$T/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$T/🗑️generated/b\"" --config "build.build-dir=\"$T/🗑️generated/b\"" "$command" --manifest-path "$HOME/.rb/rm/🌎️hub/Cargo.toml" "$@" &
build=$!
while kill -0 "$build" 2>/dev/null; do
  [ "$(df -m . | awk 'NR==2 {print $4}')" -ge 2560 ] || { echo "cargo-hub-test: below 2.5 GB free, stopping" >&2; kill "$build"; pkill -P "$build"; }
  sleep 10
done
wait "$build"
code=$?
cp "$T/🗑️generated/hub.lock.before" "$lock"
exit "$code"
