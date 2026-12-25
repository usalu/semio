#!/bin/sh
# 🧱️ The third framework turn: the real-plugin laws of the finished run (proof) and the batched hydration (reopen-hydrate). Usage (repo root), only after the coordinator's "go":
# build and restore run inside the turn the tools session holds (🗑️generated/turn-tools) and take no lock themselves.
#   SEMIO_TICKET_BUILD_LOCKED=1 sh <this file> build     sync remodel, apply both sets, compile the large-document law and the editor tests. Say "cargo free" when it ends.
#   sh <this file> run                outside the lock: run the laws, delete each test program
#   SEMIO_TICKET_BUILD_LOCKED=1 sh <this file> restore <set>...   put reopen-hydrate and/or run-trace back and compile the framework tests once more, so that rm is known to compile
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
P="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"
g="$PWD/$T/🗑️generated"
stage="$g/third-build"
case "$1" in
  run) exec python3 -I "$T/🐍️third-run.py" "$stage" ;;
  build|restore) ;;
  *) echo "usage: third-build.sh build|run|restore <set>..." >&2; exit 2 ;;
esac
[ "$SEMIO_TICKET_BUILD_LOCKED" = 1 ] || { echo "third-build.sh $1: it runs inside the turn the tools session holds and takes no lock itself; set SEMIO_TICKET_BUILD_LOCKED=1" >&2; exit 2; }
[ -e "$g/turn-tools" ] || { echo "third-build.sh $1: $g/turn-tools is missing, so the tools session holds no turn; nothing was started" >&2; exit 2; }
export SEMIO_UNIT_CACHE_REMOTE=off SEMIO_REPO_SELF_REINSTALL=off SEMIO_FLEET_FETCH=off CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-6}"
build() {
  folder="$stage/$1"; manifest="$2"; shift 2
  mkdir -p "$folder"
  sh "$T/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$T/🗑️generated/b\"" --config "build.build-dir=\"$T/🗑️generated/b\"" --config 'resolver.feature-unification="workspace"' test -Z feature-unification --manifest-path "$manifest" "$@" --no-run --message-format=json-render-diagnostics > "$folder/build.json" 2> "$folder/build.log" || { status=$?; grep -E -A14 '^error' "$folder/build.log" | head -90; echo "build of $folder failed ($status) at $(date +%T)" >&2; return "$status"; }
  python3 -I "$T/🐍️run-test-binaries.py" collect "$folder"
}
if [ "$1" = restore ]; then
  shift
  for set in "$@"; do python3 -I "$T/🐍️staged-set.py" "$set" restore || exit 4; done
  build restored "$HOME/.rb/rm/Cargo.toml" -p semio-plugin-tests-11-2 -p semio-plugin-tests-13 --lib; status=$?
  rm -rf "$stage/restored"
  echo "restored $* and compiled: exit $status at $(date +%T)"
  exit "$status"
fi
echo "build starts $(date +%T), free: $(df -h "$g" | awk 'NR==2 {print $4}')"
python3 -I "$T/🐍️staged-set.py" reopen-hydrate check || exit 4
. "$T/🐍️frozen-framework.sh"
python3 -I "$T/🐍️proof-stage.py" apply "$frozen" || exit 4
python3 -I "$T/🐍️staged-set.py" reopen-hydrate apply || exit 4
build framework "$frozen/Cargo.toml" -p semio-plugin-tests-11-2 --lib || exit 5
artifact="$frozen/✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling"
cargo update --workspace --offline --quiet --manifest-path "$artifact/Cargo.toml" || exit 3
build editor "$artifact/Cargo.toml" -p semio-s-artifact-remodel-remodeling --test editor || exit 6
echo "built $(date +%T): say cargo free"
