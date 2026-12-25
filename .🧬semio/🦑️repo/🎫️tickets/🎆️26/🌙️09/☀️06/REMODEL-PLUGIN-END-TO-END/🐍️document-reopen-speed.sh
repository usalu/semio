#!/bin/sh
# ⏩️ Builds the large-document load law with the staged hydration speed-ups. Usage (repo root), only after the first component build, inside a turn of take-turn.sh:
#   SEMIO_TICKET_BUILD_LOCKED=1 sh <this file> build    apply the staged files to ~/.rb/rm and build
#   sh <this file> run                                  run the built law, outside the lock
#   python3 -I <ticket>/🐍️document-reopen-speed.py restore
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
P="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"
stage="$PWD/$T/🗑️generated/reopen-speed"
case "$1" in
  run) exec python3 -I "$T/🐍️run-test-binaries.py" run "$stage" a_large_document_with_history --nocapture --test-threads=1 ;;
  build) ;;
  *) echo "usage: document-reopen-speed.sh build|run" >&2; exit 2 ;;
esac
[ -n "$SEMIO_TICKET_BUILD_LOCKED" ] || { echo "take a turn first: sh $T/🐍️take-turn.sh reopen" >&2; exit 2; }
python3 -I "$T/🐍️document-reopen-speed.py" apply || exit 4
mkdir -p "$stage"
SEMIO_UNIT_CACHE_REMOTE=off CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-6}" SEMIO_REPO_SELF_REINSTALL=off SEMIO_FLEET_FETCH=off sh "$T/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$T/🗑️generated/b\"" --config "build.build-dir=\"$T/🗑️generated/b\"" --config 'resolver.feature-unification="workspace"' test -Z feature-unification --manifest-path "$HOME/.rb/rm/$P/🧷️companions/🔧️tests-11-2/📦️packages/🦀️rust/Cargo.toml" -p semio-plugin-tests-11-2 --lib --no-run --message-format=json-render-diagnostics > "$stage/build.json" || { status=$?; echo "build failed ($status): fix in ~/.rb/work/reopen-speed/new and build again, or restore" >&2; exit "$status"; }
exec python3 -I "$T/🐍️run-test-binaries.py" collect "$stage"
