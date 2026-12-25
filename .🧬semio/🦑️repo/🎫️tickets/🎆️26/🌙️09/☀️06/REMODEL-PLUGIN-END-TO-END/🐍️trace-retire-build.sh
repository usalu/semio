#!/bin/sh
# 🫗️ The third step of the turn: the background release of a finished run's preview (trace-retire), compiled alone.
# A RED LAW, a build error or 15 minutes without a built pair mean: run `restore` and build the component without this set;
# reopen-retire and ready-tool stay. The laws are
#   a_released_preview_leaves_in_portions_and_returns_every_byte       the release itself: at most 512 turns, every byte freed
#   a_dismiss_during_release_answers_at_once_and_a_new_run_starts      Dismiss and a new run while the release is going on
# The turn bounds (512 portions, 8 turns for Dismiss, 64 until the run is gone, 20000 until the new run runs) are estimates;
# a red on one of them alone still means restore. The second law runs a whole reconstruction and takes several minutes.
# Usage (repo root), only from the coordinator, inside the turn:
#   SEMIO_TICKET_BUILD_LOCKED=1 sh <this file> build      apply trace-retire, lay the laws, compile the store law and the editor tests
#   sh <this file> run                                    outside the lock: run both laws, delete the test programs
#   SEMIO_TICKET_BUILD_LOCKED=1 sh <this file> restore    put rm back as it was before build; compiles nothing
# The turn marker is 🗑️generated/turn-tools; SEMIO_TURN_MARKER=<name> names another one.
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
g="$PWD/$T/🗑️generated"
stage="$g/trace-retire"
marker="$g/${SEMIO_TURN_MARKER:-turn-tools}"
case "$1" in
  run)
    status=0
    [ -f "$stage/store/tests.json" ] && { python3 -I "$T/🐍️run-test-binaries.py" run "$stage/store" a_released_preview --nocapture --test-threads=1 || status=101; }
    [ -f "$stage/editor/tests.json" ] && { python3 -I "$T/🐍️run-test-binaries.py" run "$stage/editor" a_dismiss_during_release --nocapture --test-threads=1 || status=101; }
    [ "$status" = 0 ] || echo "trace-retire: red, restore it" >&2
    exit "$status" ;;
  build|restore) ;;
  *) echo "usage: trace-retire-build.sh build|run|restore" >&2; exit 2 ;;
esac
[ "$SEMIO_TICKET_BUILD_LOCKED" = 1 ] || { echo "trace-retire-build.sh $1: it runs inside the coordinator's turn and takes no lock itself; set SEMIO_TICKET_BUILD_LOCKED=1" >&2; exit 2; }
[ -e "$marker" ] || { echo "trace-retire-build.sh $1: $marker is missing, so no turn is held; nothing was started" >&2; exit 2; }
frozen="$HOME/.rb/rm"
artifact="$frozen/✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling"
example="$artifact/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🛰️synthetic-orbit/🧪️tests/🧩️example"
if [ "$1" = restore ]; then
  python3 -I "$T/🐍️staged-set.py" trace-retire restore || exit 4
  rm -f "$example/🫗️release/🦀️.rs"
  [ -f "$example/🦀️.rs" ] && sed -i '' '/include!("🫗️release\/🦀️.rs");/d' "$example/🦀️.rs"
  echo "trace-retire restored at $(date +%T); nothing was compiled"
  exit 0
fi
export SEMIO_UNIT_CACHE_REMOTE=off SEMIO_REPO_SELF_REINSTALL=off SEMIO_FLEET_FETCH=off CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-6}"
build() {
  folder="$stage/$1"; manifest="$2"; shift 2
  mkdir -p "$folder"
  sh "$T/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$T/🗑️generated/b\"" --config "build.build-dir=\"$T/🗑️generated/b\"" --config 'resolver.feature-unification="workspace"' test -Z feature-unification --manifest-path "$manifest" "$@" --no-run --message-format=json-render-diagnostics > "$folder/build.json" 2> "$folder/build.log" || { status=$?; grep -E -A14 '^error' "$folder/build.log" | head -90; echo "build of $folder failed ($status) at $(date +%T): restore" >&2; return "$status"; }
  python3 -I "$T/🐍️run-test-binaries.py" collect "$folder"
}
echo "build starts $(date +%T)"
python3 -I "$T/🐍️staged-set.py" trace-retire check || exit 4
. "$T/🐍️frozen-framework.sh"
python3 -I "$T/🐍️staged-set.py" trace-retire apply || exit 4
mkdir -p "$example/🫗️release"
cp "$HOME/.rb/work/trace-retire/law/🫗️release/🦀️.rs" "$example/🫗️release/🦀️.rs" || exit 4
grep -q '🫗️release/' "$example/🦀️.rs" || printf '\ninclude!("🫗️release/🦀️.rs");\n' >> "$example/🦀️.rs"
cargo update --workspace --offline --quiet --manifest-path "$artifact/Cargo.toml" || exit 3
build editor "$artifact/Cargo.toml" -p semio-s-artifact-remodel-remodeling --test editor || exit 6
build store "$frozen/🧰️framework/🔨️modules/⏯️tool-run/📦️packages/🦀️rust/Cargo.toml" -p semio-framework-tool-run --lib || exit 5
echo "built $(date +%T): say cargo free"
