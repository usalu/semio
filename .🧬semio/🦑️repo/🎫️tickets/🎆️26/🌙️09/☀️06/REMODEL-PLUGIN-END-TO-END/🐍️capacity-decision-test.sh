#!/bin/sh
# 🧪️ Native test of the capacity decision crate with the registered Cargo while the installed repo binary is stale. Usage (repo root): sh <this file> [cargo test args]
target="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated/cd"
CARGO_BUILD_JOBS=2 SEMIO_REPO_SELF_REINSTALL=off exec repo tools exec cargo --language en -- --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config "build.target-dir=\"$target\"" --config "build.build-dir=\"$target\"" test -p semio-framework-capacity-decision --no-fail-fast "$@"
