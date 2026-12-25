#!/bin/sh
# 🐘️ Builds and runs one framework runtime law in ~/.rb/rm under the shared build lock, after laying the part-6 large-command law over it.
# The lock covers the overlay and the compile only; the test binary runs after its release. Usage (repo root): sh <this file> <filter>
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
if [ -z "$SEMIO_TICKET_BUILD_LOCKED" ]; then
  SEMIO_TICKET_RUN_STAGE=$(mktemp -d "$PWD/$T/🗑️generated/run.XXXXXX") || exit 3
  export SEMIO_TICKET_RUN_STAGE
  SEMIO_TICKET_BUILD_LOCKED=1 /usr/bin/lockf -k "$T/🗑️generated/remodel-turn.lock" /usr/bin/lockf -k "$T/🗑️generated/build.lock" sh "$0" "$@" || { status=$?; rm -rf "$SEMIO_TICKET_RUN_STAGE"; exit "$status"; }
  exec python3 -I "$T/🐍️run-test-binaries.py" run "$SEMIO_TICKET_RUN_STAGE" "$1" --nocapture --test-threads=1
fi
P="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"
part="$P/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-6"
mkdir -p "$HOME/.rb/rm/$part/📥️large-command-ingress"
cp "$part/📥️large-command-ingress/🦀️.rs" "$HOME/.rb/rm/$part/📥️large-command-ingress/🦀️.rs"
grep -q large-command-ingress "$HOME/.rb/rm/$part/🦀️.rs" || printf 'include!("📥️large-command-ingress/🦀️.rs");\n' >> "$HOME/.rb/rm/$part/🦀️.rs"
for f in "$P/🧷️companions/🔧️tests-11-2/📦️packages/🦀️rust/Cargo.toml" "$P/🧷️companions/🥬️tests-05-4/📦️packages/🦀️rust/Cargo.toml" "$P/🎮️command/📥️admission/🦀️.rs"; do cp "$f" "$HOME/.rb/rm/$f"; done
ticket="$T"
limited="🧰️framework/🔨️modules/🎠️kernel/🎞️media-jobs/🦀️.rs $P/🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs $P/⚛️reactor/🔄️turn/⌨️command-ingress-turn/🦀️.rs"
saved=$(mktemp -d "$SEMIO_TICKET_RUN_STAGE/rm.XXXXXX") || exit 3
n=0; for f in $limited; do n=$((n + 1)); cp "$HOME/.rb/rm/$f" "$saved/$n"; done
restore() { n=0; for f in $limited; do n=$((n + 1)); cp "$saved/$n" "$HOME/.rb/rm/$f"; done; }
python3 -I "$T/🐍️import-limit-rm.py" "$HOME/.rb/rm" && python3 -I "$T/🐍️command-stall-rm.py" "$HOME/.rb/rm" || { restore; exit 4; }
python3 -I "$T/🐍️decoder-ownership-fix.py" "$HOME/.rb/rm" || exit 4
SEMIO_UNIT_CACHE_REMOTE=off CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-6}" SEMIO_REPO_SELF_REINSTALL=off SEMIO_FLEET_FETCH=off sh "$T/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$ticket/🗑️generated/b\"" --config "build.build-dir=\"$ticket/🗑️generated/b\"" --config 'resolver.feature-unification="workspace"' test -Z feature-unification --manifest-path "$HOME/.rb/rm/$P/🧷️companions/🔧️tests-11-2/📦️packages/🦀️rust/Cargo.toml" -p semio-plugin-tests-11-2 --lib --no-run --message-format=json-render-diagnostics > "$SEMIO_TICKET_RUN_STAGE/build.json" || { status=$?; restore; exit "$status"; }
exec python3 -I "$T/🐍️run-test-binaries.py" collect "$SEMIO_TICKET_RUN_STAGE"
