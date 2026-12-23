#!/bin/sh
# 🧪️ Native test, one run at a time, of a framework crate through the registered Cargo, sharing the ticket target dir of 🐍️cargo-direct-test.sh.
# Usage (repo root): sh <this file> <manifest dir> <package> <test filter> [libtest args]
[ -n "$SEMIO_TICKET_BUILD_LOCKED" ] || { mkdir -p ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated"; SEMIO_TICKET_BUILD_LOCKED=1 exec /usr/bin/lockf -k ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated/build.lock" sh "$0" "$@"; }
ticket=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
manifest=$1/Cargo.toml
package=$2
filter=$3
shift 3
SEMIO_UNIT_CACHE_REMOTE=off CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}" SEMIO_REPO_SELF_REINSTALL=off exec sh ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$ticket/🗑️generated/b\"" --config "build.build-dir=\"$ticket/🗑️generated/b\"" test --manifest-path "$manifest" -p "$package" --lib -- "$filter" "$@"
