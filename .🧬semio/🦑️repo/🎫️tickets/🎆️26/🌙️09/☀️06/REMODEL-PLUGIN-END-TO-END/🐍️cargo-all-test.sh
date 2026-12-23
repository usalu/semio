#!/bin/sh
# 🧪️ Builds and runs every test target of the remodel Cargo workspace (lib tests and integration targets) in one queue
# slot through the registered Cargo; a crate that does not compile does not stop the others. SEMIO_TICKET_PACKAGES="-p a -p b"
# narrows the build to those packages. Usage (repo root): sh <this file> [libtest args]
generated=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated"
if [ -z "$SEMIO_TICKET_BUILD_LOCKED" ]; then
  mkdir -p "$generated"
  SEMIO_TICKET_RUN_STAGE=$(mktemp -d "$PWD/$generated/run.XXXXXX") || exit 3
  export SEMIO_TICKET_RUN_STAGE
  SEMIO_TICKET_BUILD_LOCKED=1 /usr/bin/lockf -k "$generated/build.lock" sh "$0" "$@"
  status=$?
  [ "$status" = 0 ] || { rm -rf "$SEMIO_TICKET_RUN_STAGE"; exit "$status"; }
  uncompiled=0
  [ ! -e "$SEMIO_TICKET_RUN_STAGE/uncompiled" ] || uncompiled=1
  python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🐍️run-test-binaries.py" run "$SEMIO_TICKET_RUN_STAGE" "$@" || exit $?
  exit "$uncompiled"
fi
ticket=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
. ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🐍️frozen-framework.sh"
cargo update --workspace --offline --quiet --manifest-path "$frozen/✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/Cargo.toml" || exit 3
status=0
CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}" SEMIO_REPO_SELF_REINSTALL=off sh ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$ticket/🗑️generated/b\"" --config "build.build-dir=\"$ticket/🗑️generated/b\"" --config 'resolver.feature-unification="workspace"' build -Z feature-unification --manifest-path "$frozen/✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/Cargo.toml" ${SEMIO_TICKET_PACKAGES:---workspace} --tests --keep-going --message-format=json-render-diagnostics > "$SEMIO_TICKET_RUN_STAGE/build.json" || status=$?
python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🐍️run-test-binaries.py" collect "$SEMIO_TICKET_RUN_STAGE" || exit $?
[ "$status" = 0 ] || { echo "cargo-all-test: some targets did not compile; running the others" >&2; : > "$SEMIO_TICKET_RUN_STAGE/uncompiled"; }
exit 0
