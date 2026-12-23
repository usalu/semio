#!/bin/sh
# 🧪️ Fast Finalize reproduction: builds the last compiling remodel sources plus 🐍️scripted-finalize-overlay.py against the frozen framework, then runs one case per argument (ops,leaves,bytes).
# Usage (repo root): sh <this file> 1,16,4096 2,16,4096 ...
ticket=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
generated="$ticket/🗑️generated"
if [ -z "$SEMIO_TICKET_BUILD_LOCKED" ]; then
  mkdir -p "$generated/scripted"
  SEMIO_TICKET_BUILD_LOCKED=1 /usr/bin/lockf -k "$generated/build.lock" sh "$0" build || exit $?
  cd "$HOME/.rb/rm/✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling" || exit 3
  binary="$OLDPWD/$generated/scripted/editor"
  for case in "$@"; do
    echo "== case $case"
    SEMIO_SCRIPTED_RUN="$case" RUST_MIN_STACK=33554432 CARGO_MANIFEST_DIR="$PWD" "$binary" scripted_run_finalizes --nocapture 2>&1 | grep -E "finalized in|made no published progress|panicked|test result" | cut -c1-1500
  done
  exit 0
fi
SEMIO_REMODEL_GOOD=1
. "$ticket/🐍️frozen-framework.sh"
python3 -I "$ticket/🐍️scripted-finalize-overlay.py" "$frozen" || exit 3
cargo update --workspace --offline --quiet --manifest-path "$frozen/✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/Cargo.toml" || exit 3
stage=$(mktemp -d "$PWD/$generated/run.XXXXXX") || exit 3
CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}" SEMIO_UNIT_CACHE_REMOTE=off SEMIO_REPO_SELF_REINSTALL=off sh "$ticket/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$generated/b\"" --config "build.build-dir=\"$generated/b\"" --config 'resolver.feature-unification="workspace"' test -Z feature-unification --manifest-path "$frozen/✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/Cargo.toml" -p semio-s-artifact-remodel-remodeling --test editor --no-run --message-format=json-render-diagnostics > "$stage/build.json"
status=$?
if [ "$status" = 0 ]; then
  built=$(python3 -I -c 'import json,sys
print([m["executable"] for m in map(json.loads, open(sys.argv[1])) if m.get("reason")=="compiler-artifact" and m.get("executable") and m["target"]["name"]=="editor"][0])' "$stage/build.json") && cp -c "$built" "$generated/scripted/editor" || status=3
fi
rm -rf "$stage"
. "$ticket/🐍️frozen-framework.sh"
exit $status
