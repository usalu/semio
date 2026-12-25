#!/bin/sh
# 🧱️ The second component build's framework turn: the hydration speed-ups and the finalized-run preview and screen-answer fixes, with their laws. Usage (repo root), when the coordinator gives the lock, inside a turn of take-turn.sh:
#   SEMIO_TICKET_BUILD_LOCKED=1 sh <this file> build    apply both staged sets to ~/.rb/rm and build
#   sh <this file> run                                  run the built laws, outside the lock
#   python3 -I <ticket>/🐍️staged-set.py reopen-speed|run-trace restore
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
P="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"
stage="$PWD/$T/🗑️generated/${SECOND_STAGE:-second-build}"
case "$1" in
  run) exec python3 -I "$T/🐍️run-test-binaries.py" run "$stage" a_large_document_with_history a_published_run_clears an_aborted_run_keeps the_screen_is_answered a_finalized_run_of_many a_tool_run_trace_is_drawn --nocapture --test-threads=1 ;;
  build) ;;
  *) echo "usage: second-build.sh build|run" >&2; exit 2 ;;
esac
[ -n "$SEMIO_TICKET_BUILD_LOCKED" ] || { echo "take a turn first: sh $T/🐍️take-turn.sh reopen" >&2; exit 2; }
python3 -I "$T/🐍️staged-set.py" reopen-speed check && python3 -I "$T/🐍️staged-set.py" run-trace check || exit 4
python3 -I "$T/🐍️staged-set.py" reopen-speed apply && python3 -I "$T/🐍️staged-set.py" run-trace apply || exit 4
mkdir -p "$stage"
build() { SEMIO_UNIT_CACHE_REMOTE=off CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-6}" SEMIO_REPO_SELF_REINSTALL=off SEMIO_FLEET_FETCH=off sh "$T/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$T/🗑️generated/b\"" --config "build.build-dir=\"$T/🗑️generated/b\"" --config 'resolver.feature-unification="workspace"' test -Z feature-unification --manifest-path "$HOME/.rb/rm/$P/🧷️companions/🔧️tests-11-2/📦️packages/🦀️rust/Cargo.toml" "$@" --no-run --message-format=json-render-diagnostics; }
build -p semio-plugin-tests-11-2 -p semio-plugin-tests-13 --lib > "$stage/build.json" || { status=$?; echo "build failed ($status): fix in ~/.rb/work/{reopen-speed,run-trace}/new and build again, or restore" >&2; exit "$status"; }
exec python3 -I "$T/🐍️run-test-binaries.py" collect "$stage"
