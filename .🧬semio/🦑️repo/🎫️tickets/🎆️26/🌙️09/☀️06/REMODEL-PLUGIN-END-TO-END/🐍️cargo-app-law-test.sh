#!/bin/sh
# 🧪️ One native test target of any frozen-copy package, on the ticket build lock and target dir: a second app running a shared framework law.
# Usage (repo root): sh <this file> <manifest dir under the frozen copy> <package> <cargo target flag, e.g. --lib or --test=name> <test filter> [libtest args]
[ -n "$SEMIO_TICKET_BUILD_LOCKED" ] || { mkdir -p ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated"; SEMIO_TICKET_BUILD_LOCKED=1 exec /usr/bin/lockf -k ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated/build.lock" sh "$0" "$@"; }
ticket=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
manifest=$1/Cargo.toml
package=$2
target=$3
filter=$4
shift 4
. ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🐍️frozen-framework.sh"
cargo update --workspace --offline --quiet --manifest-path "$frozen/$manifest" || exit 3
CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}" SEMIO_REPO_SELF_REINSTALL=off exec sh ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$ticket/🗑️generated/b\"" --config "build.build-dir=\"$ticket/🗑️generated/b\"" --config 'resolver.feature-unification="workspace"' test -Z feature-unification --manifest-path "$frozen/$manifest" -p "$package" $target -- "$filter" "$@"
