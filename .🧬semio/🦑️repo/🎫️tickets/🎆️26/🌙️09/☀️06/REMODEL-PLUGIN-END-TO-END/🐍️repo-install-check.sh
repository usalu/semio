#!/bin/sh
# 🔎️ Type-checks or tests crates of the native repo command with the registered Cargo while the installed repo binary is stale. Usage (repo root): sh <this file> <cargo subcommand and args>
target="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated/ri"
CARGO_BUILD_JOBS=1 SEMIO_REPO_SELF_REINSTALL=off exec repo tools exec cargo --language en -- --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=0 --config "build.target-dir=\"$target\"" --config "build.build-dir=\"$target\"" "$@"
