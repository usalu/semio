#!/bin/sh
# 🔎️ Type check of several remodel crates and their tests, for fixing all errors of a run at once. Run inside a held turn (take-turn.sh). Usage (repo root): SEMIO_TRACK=<track> sh <this file> "<package> …"
ticket=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
packages=""
for package in $1; do packages="$packages -p $package"; done
shift
. ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🐍️frozen-framework.sh"
cargo update --workspace --offline --quiet --manifest-path "$frozen/✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/Cargo.toml" || exit 3
CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-6}" SEMIO_REPO_SELF_REINSTALL=off exec sh ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$ticket/🗑️generated/b\"" --config "build.build-dir=\"$ticket/🗑️generated/b\"" --config 'resolver.feature-unification="workspace"' check --keep-going -Z feature-unification --manifest-path "$frozen/✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/Cargo.toml" $packages --lib --tests --message-format=short
