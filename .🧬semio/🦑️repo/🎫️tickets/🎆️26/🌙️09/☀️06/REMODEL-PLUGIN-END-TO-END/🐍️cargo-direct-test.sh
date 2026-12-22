#!/bin/sh
# 🧪️ One-job native test of a remodel crate through the registered Cargo, bypassing the repository ingress while the installed repo cannot serve it.
# Usage (repo root): sh <this file> <package> <test filter> [libtest args]
ticket=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
package=$1
filter=$2
shift 2
CARGO_BUILD_JOBS=1 SEMIO_REPO_SELF_REINSTALL=off exec repo tools exec cargo --language en -- --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$ticket/🗑️generated/b\"" --config "build.build-dir=\"$ticket/🗑️generated/b\"" test --manifest-path "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/Cargo.toml" -p "$package" --lib -- "$filter" "$@"
