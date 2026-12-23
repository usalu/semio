#!/bin/sh
# 🚦️ One Cargo verb on the manifest of a crate of the repo command, one run at a time on the ticket build lock, sharing the target dir of 🐍️cargo-direct-test.sh.
# Usage (repo root): sh <this file> <manifest dir> <cargo verb> [cargo args]
ticket=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
[ -n "$SEMIO_TICKET_BUILD_LOCKED" ] || { mkdir -p "$ticket/🗑️generated"; SEMIO_TICKET_BUILD_LOCKED=1 exec /usr/bin/lockf -k "$ticket/🗑️generated/build.lock" sh "$0" "$@"; }
manifest=$1/Cargo.toml
verb=$2
shift 2
SEMIO_UNIT_CACHE_REMOTE=off CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}" SEMIO_REPO_SELF_REINSTALL=off exec sh ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$ticket/🗑️generated/b\"" --config "build.build-dir=\"$ticket/🗑️generated/b\"" "$verb" --manifest-path "$manifest" "$@"
