#!/bin/sh
# 🐘️ Builds the large-document load law of the plugin exchange in ~/.rb/rm, before (exchange drops the paged parent) or after its fix. Usage (repo root), inside a turn of take-turn.sh:
#   SEMIO_TICKET_BUILD_LOCKED=1 sh <this file> before|after      build into 🗑️generated/reopen-<phase>
#   sh <this file> run before|after                              run the built law, outside the lock
#   sh <this file> restore                                       put the backed-up ~/.rb/rm files back
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
P="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"
N="$HOME/.rb/work/reopen/new"
B="$HOME/.rb/work/reopen/rm-backup"
E="$P/⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/🦀️.rs"
G="$P/🗃️document/🗄️document-archive-load/📥️paged-parent.rs"
W="$P/🗃️document/🗄️document-archive-load/📥️whole-pack.rs"
IO="🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🚪️io/🦀️.rs"
part="$P/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-6"
D="$part/📥️large-document-load/🦀️.rs"
restore() { for f in "$E" "$G" "$IO" "$part/🦀️.rs"; do cp "$B/$f" "$HOME/.rb/rm/$f"; done; rm -f "${HOME:?}/.rb/rm/${W:?}" "${HOME:?}/.rb/rm/${D:?}"; }
case "$1" in
  restore) restore; exit ;;
  run) exec python3 -I "$T/🐍️run-test-binaries.py" run "$PWD/$T/🗑️generated/reopen-$2" a_large_document_with_history --nocapture --test-threads=1 ;;
  before|after) ;;
  *) echo "usage: document-reopen-law.sh before|after|run <phase>|restore" >&2; exit 2 ;;
esac
[ -n "$SEMIO_TICKET_BUILD_LOCKED" ] || { echo "take a turn first: sh $T/🐍️take-turn.sh reopen" >&2; exit 2; }
mkdir -p "$HOME/.rb/rm/$part/📥️large-document-load"
grep -q large-document-load "$HOME/.rb/rm/$part/🦀️.rs" || printf 'include!("📥️large-document-load/🦀️.rs");\n' >> "$HOME/.rb/rm/$part/🦀️.rs"
for f in "$G" "$W" "$IO" "$D"; do cp "$N/$f" "$HOME/.rb/rm/$f"; done
if [ "$1" = after ]; then cp "$N/$E" "$HOME/.rb/rm/$E"; else cp "$B/$E" "$HOME/.rb/rm/$E"; fi
stage="$PWD/$T/🗑️generated/reopen-$1"
mkdir -p "$stage"
SEMIO_UNIT_CACHE_REMOTE=off CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-6}" SEMIO_REPO_SELF_REINSTALL=off SEMIO_FLEET_FETCH=off sh "$T/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$T/🗑️generated/b\"" --config "build.build-dir=\"$T/🗑️generated/b\"" --config 'resolver.feature-unification="workspace"' test -Z feature-unification --manifest-path "$HOME/.rb/rm/$P/🧷️companions/🔧️tests-11-2/📦️packages/🦀️rust/Cargo.toml" -p semio-plugin-tests-11-2 --lib --no-run --message-format=json-render-diagnostics > "$stage/build.json" || { status=$?; echo "build failed ($status); run 'restore' unless you rebuild in this turn" >&2; exit "$status"; }
exec python3 -I "$T/🐍️run-test-binaries.py" collect "$stage"
