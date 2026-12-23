#!/bin/sh
# 🧪️ One-job native test of a stdio jpg crate through the registered Cargo, bypassing the repository ingress while the installed repo cannot serve it.
# Usage (repo root): sh <this file> <package> <test filter> [libtest args]
[ -n "$SEMIO_TICKET_BUILD_LOCKED" ] || { mkdir -p ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated"; SEMIO_TICKET_BUILD_LOCKED=1 exec /usr/bin/lockf -k ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated/build.lock" sh "$0" "$@"; }
ticket=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
package=$1
filter=$2
shift 2
. ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🐍️frozen-framework.sh"
# ✂️ The sqlite snapshot laws do not compile against the current value retirement API (another owner); they are left out of this copy only.
perl -0pi -e 's/#\[cfg\(test\)\]\n#\[path = "[^"]*🪶️sqlite\/📸️snapshot\/🧪️tests[^"]*"\]\nmod \w+;\n//' "$frozen/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/🦀️.rs"
SEMIO_REPO_SELF_REINSTALL=off sh ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🐍️native-cargo.sh" update --workspace --offline --quiet --manifest-path "$frozen/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/Cargo.toml" || exit 3
CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}" SEMIO_REPO_SELF_REINSTALL=off exec sh ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$ticket/🗑️generated/b\"" --config "build.build-dir=\"$ticket/🗑️generated/b\"" test --manifest-path "$frozen/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/Cargo.toml" -p "$package" --lib -- "$filter" "$@"
