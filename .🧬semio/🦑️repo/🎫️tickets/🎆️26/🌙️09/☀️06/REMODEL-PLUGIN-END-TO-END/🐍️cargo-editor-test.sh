#!/bin/sh
# 🧪️ Native test of the remodeling `editor` integration target through the registered Cargo, bypassing the repository ingress while the installed repo cannot serve it.
# Builds under the shared lock, saves the compiled remodel sources in ~/.rb/good for the component build, then runs the test binary without the lock. Usage (repo root): sh <this file> <test filter> [libtest args]
generated=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated"
if [ -z "$SEMIO_TICKET_BUILD_LOCKED" ]; then
  mkdir -p "$generated"
  SEMIO_TICKET_RUN_STAGE=$(mktemp -d "$PWD/$generated/run.XXXXXX") || exit 3
  export SEMIO_TICKET_RUN_STAGE
  SEMIO_TICKET_BUILD_LOCKED=1 /usr/bin/lockf -k "$generated/remodel-turn.lock" /usr/bin/lockf -k "$generated/build.lock" sh "$0" "$@"
  status=$?
  [ "$status" = 0 ] || { rm -rf "$SEMIO_TICKET_RUN_STAGE"; exit "$status"; }
  exec python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🐍️run-test-binaries.py" run "$SEMIO_TICKET_RUN_STAGE" "$@"
fi
ticket=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
package=semio-s-artifact-remodel-remodeling
. ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🐍️frozen-framework.sh"
cargo update --workspace --offline --quiet --manifest-path "$frozen/✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/Cargo.toml" || exit 3
waited=""
[ -n "$SEMIO_TICKET_RUN_STAGE" ] || { waited=1; SEMIO_TICKET_RUN_STAGE=$(mktemp -d "$PWD/$ticket/🗑️generated/run.XXXXXX") || exit 3; }
CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}" SEMIO_REPO_SELF_REINSTALL=off sh ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$ticket/🗑️generated/b\"" --config "build.build-dir=\"$ticket/🗑️generated/b\"" --config 'resolver.feature-unification="workspace"' test -Z feature-unification --manifest-path "$frozen/✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/Cargo.toml" -p "$package" --test editor --no-run --message-format=json-render-diagnostics > "$SEMIO_TICKET_RUN_STAGE/build.json" || exit $?
python3 -I "$ticket/🐍️run-test-binaries.py" collect "$SEMIO_TICKET_RUN_STAGE" || exit $?
good="$HOME/.rb/good"; mkdir -p "$good/✏️s/🔌️plugins/📸️remodel" && /usr/bin/rsync -a --checksum --delete "$frozen/✏️s/🔌️plugins/📸️remodel/" "$good/✏️s/🔌️plugins/📸️remodel/" && date "+%F %T" > "$good/stamp"
[ -z "$waited" ] || exec python3 -I "$ticket/🐍️run-test-binaries.py" run "$SEMIO_TICKET_RUN_STAGE" "$@"
