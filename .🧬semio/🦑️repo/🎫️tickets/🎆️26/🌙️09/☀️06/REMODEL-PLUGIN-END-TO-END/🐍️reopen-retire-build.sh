#!/bin/sh
# ♻️ The reopen turn: the retirement progress of a loading document, with its real-plugin laws. Usage (repo root):
#   SEMIO_TICKET_BUILD_LOCKED=1 sh <this file> build    in the slot the coordinator gives: apply reopen-retire, lay the law and samples into ~/.rb/rm, compile the editor tests
#   sh <this file> run                                  outside the lock: run the reopen laws, delete the test program
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
g="$PWD/$T/🗑️generated"
stage="$g/reopen-retire"
case "$1" in
  run) exec python3 -I "$T/🐍️run-test-binaries.py" run "$stage" a_saved_ a_fresh_capture_with_photos --nocapture --test-threads=1 ;;
  build) ;;
  *) echo "usage: reopen-retire-build.sh build|run" >&2; exit 2 ;;
esac
[ "$SEMIO_TICKET_BUILD_LOCKED" = 1 ] || { echo "reopen-retire-build.sh: run it in the slot the coordinator gives, with SEMIO_TICKET_BUILD_LOCKED=1" >&2; exit 2; }
export SEMIO_UNIT_CACHE_REMOTE=off SEMIO_REPO_SELF_REINSTALL=off SEMIO_FLEET_FETCH=off CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-6}"
python3 -I "$T/🐍️staged-set.py" reopen-retire check || exit 4
. "$T/🐍️frozen-framework.sh"
python3 -I "$T/🐍️staged-set.py" reopen-retire apply || exit 4
if python3 -I "$T/🐍️staged-set.py" ready-tool check 2>/dev/null; then
  python3 -I "$T/🐍️staged-set.py" ready-tool apply || exit 4
elif python3 -I "$T/🐍️staged-set.py" trace-retire check; then
  echo "ready-tool is contained in the applied trace-retire set"
else
  exit 4
fi
artifact="$frozen/✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling"
example="$artifact/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🛰️synthetic-orbit/🧪️tests/🧩️example"
mkdir -p "$example/♻️reopen"
cp "$HOME/.rb/work/reopen-retire/law/♻️reopen/🦀️.rs" "$example/♻️reopen/🦀️.rs" || exit 4
grep -q '♻️reopen/' "$example/🦀️.rs" || printf '\ninclude!("♻️reopen/🦀️.rs");\n' >> "$example/🦀️.rs"
mkdir -p "$example/🧭️ready-tool"
cp "$HOME/.rb/work/ready-tool/law/🧭️ready-tool/🦀️.rs" "$example/🧭️ready-tool/🦀️.rs" || exit 4
grep -q '🧭️ready-tool/' "$example/🦀️.rs" || printf '\ninclude!("🧭️ready-tool/🦀️.rs");\n' >> "$example/🦀️.rs"
samples='✏️s/🧑‍💻dev/🎭️variants/📸️remodel/🎁️samples/🖼️assets'
mkdir -p "$frozen/$samples" && cp "$samples"/figure.glb "$samples"/figure-*.jpg "$frozen/$samples/" || exit 4
cargo update --workspace --offline --quiet --manifest-path "$artifact/Cargo.toml" || exit 3
mkdir -p "$stage"
sh "$T/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$T/🗑️generated/b\"" --config "build.build-dir=\"$T/🗑️generated/b\"" --config 'resolver.feature-unification="workspace"' test -Z feature-unification --manifest-path "$artifact/Cargo.toml" -p semio-s-artifact-remodel-remodeling --test editor --no-run --message-format=json-render-diagnostics > "$stage/build.json" 2> "$stage/build.log" || { status=$?; grep -E -A14 '^error' "$stage/build.log" | head -90; echo "build failed ($status) at $(date +%T)" >&2; exit "$status"; }
python3 -I "$T/🐍️run-test-binaries.py" collect "$stage"
echo "built $(date +%T): say cargo free"
