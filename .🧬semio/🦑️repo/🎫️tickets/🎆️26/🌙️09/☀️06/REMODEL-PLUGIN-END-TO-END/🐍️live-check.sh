#!/bin/sh
# 🔎️ Compile proof of the LIVE remodel crates (artifact with its tests, editor, ingest commands, io, io read and write): one compiler, under a 1500 MB grant, into the shared test target.
# Cargo may rewrite the live Cargo.lock of the remodel workspace. Usage (repo root): sh <this file>; inside a held turn with SEMIO_TICKET_BUILD_LOCKED=1.
ticket=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
g="$ticket/🗑️generated"
if [ -z "$SEMIO_TICKET_BUILD_LOCKED" ]; then
  mkdir -p "$g"
  SEMIO_TICKET_BUILD_LOCKED=1 exec /usr/bin/lockf -k "$g/remodel-turn.lock" /usr/bin/lockf -k "$g/build.lock" sh "$0"
fi
export SEMIO_UNIT_CACHE_REMOTE=off SEMIO_REPO_SELF_REINSTALL=off SEMIO_FLEET_FETCH=off
p=semio-s-artifact-remodel-remodeling
manifest="$PWD/✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/Cargo.toml"
CARGO_BUILD_JOBS=1 sh "$ticket/🐍️granted.sh" 1500 sh "$ticket/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$ticket/🗑️generated/b\"" --config "build.build-dir=\"$ticket/🗑️generated/b\"" --config 'resolver.feature-unification="workspace"' check -Z feature-unification --manifest-path "$manifest" -p "$p" -p "$p-editor" -p "$p-cmd-ingest" -p "$p-io" -p "$p-read" -p "$p-write" --lib --tests --keep-going > "$g/live-check.log" 2>&1
status=$?
echo "live check exit $status"
grep -E -A14 '^error' "$g/live-check.log" | head -120
exit "$status"
