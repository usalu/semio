#!/bin/sh
# 🌫️ 🐍️cargo-multi-test.sh for the inputs track: also adds the depth PNG functions to the pixels module of ~/.rb/rm while it holds the lock,
# and restores that module when the build fails. Usage (repo root): SEMIO_TRACK=inputs sh <this file> "<package> …" [libtest args]
generated=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated"
if [ -z "$SEMIO_TICKET_BUILD_LOCKED" ]; then
  mkdir -p "$generated"
  SEMIO_TICKET_RUN_STAGE=$(mktemp -d "$PWD/$generated/run.XXXXXX") || exit 3
  export SEMIO_TICKET_RUN_STAGE
  SEMIO_TICKET_BUILD_LOCKED=1 /usr/bin/lockf -k "$generated/remodel-turn.lock" /usr/bin/lockf -k "$generated/build.lock" sh "$0" "$@"
  status=$?
  [ "$status" = 0 ] || { rm -rf "$SEMIO_TICKET_RUN_STAGE"; exit "$status"; }
  shift 1
  exec python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🐍️run-test-binaries.py" run "$SEMIO_TICKET_RUN_STAGE" "$@"
fi
ticket=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
backup=$(mktemp -d "$HOME/.rb/work/inputs/pixels.XXXXXX") || exit 3
pixels="🧰️framework/🔨️modules/🔲️pixels"
/usr/bin/rsync -a "$HOME/.rb/rm/$pixels/" "$backup/" || exit 3
restore_pixels() { /usr/bin/rsync -a --checksum "$backup/" "$HOME/.rb/rm/$pixels/"; }
python3 -I "$ticket/🐍️pixels-depth-rm.py" "$HOME/.rb/rm" || { restore_pixels; exit 3; }
packages=""
for package in $1; do packages="$packages -p $package"; done
shift
. ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🐍️frozen-framework.sh"
cargo update --workspace --offline --quiet --manifest-path "$frozen/✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/Cargo.toml" || exit 3
if [ -n "$SEMIO_TICKET_RUN_STAGE" ]; then
  CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-6}" SEMIO_REPO_SELF_REINSTALL=off sh ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$ticket/🗑️generated/b\"" --config "build.build-dir=\"$ticket/🗑️generated/b\"" --config 'resolver.feature-unification="workspace"' test -Z feature-unification --manifest-path "$frozen/✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/Cargo.toml" $packages --lib --no-fail-fast --no-run --message-format=json-render-diagnostics > "$SEMIO_TICKET_RUN_STAGE/build.json" || { status=$?; restore_pixels; exit $status; }
  rm -rf "$backup"
  exec python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🐍️run-test-binaries.py" collect "$SEMIO_TICKET_RUN_STAGE"
fi
CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-6}" SEMIO_REPO_SELF_REINSTALL=off exec sh ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$ticket/🗑️generated/b\"" --config "build.build-dir=\"$ticket/🗑️generated/b\"" --config 'resolver.feature-unification="workspace"' test -Z feature-unification --manifest-path "$frozen/✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/Cargo.toml" $packages --lib --no-fail-fast -- "$@"
