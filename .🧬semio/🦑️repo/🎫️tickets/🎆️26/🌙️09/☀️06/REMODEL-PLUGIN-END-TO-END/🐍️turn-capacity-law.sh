#!/bin/sh
# 🎟️ Under one build lock: applies the turn-capacity bound and both laws to ~/.rb/rm, runs them, and restores rm if it does not compile. Usage (repo root): sh <this file>
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
[ -n "$SEMIO_TICKET_BUILD_LOCKED" ] || { SEMIO_TICKET_BUILD_LOCKED=1 exec /usr/bin/lockf -k "$T/🗑️generated/build.lock" sh "$0" "$@"; }
base="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime"
value="🧰️framework/🔨️modules/🌱️value/🫴️receiving"
G="$T/🗑️generated"; backup="$G/turn-capacity-backup"; mkdir -p "$backup"
files="$base/🎞️command/📥️custody/🛂️manifest/metadata.json $base/🎞️command/📥️custody/🛂️manifest/metadata-tests.rs $base/🎞️command/📥️custody/🛂️manifest/🦀️.rs $base/🧰️ops/🧪️tests/original-view-read.rs $value/🎟️turn/🦀️.rs $value/🎟️turn/🧪️tests/🧫️fixtures/🔣️.json $value/📦️packages/🦀️rust/Cargo.toml"
n=0; for f in $files; do n=$((n+1)); cp "$HOME/.rb/rm/$f" "$backup/$n"; done
python3 -I "$T/🐍️turn-capacity-change.py" "$HOME/.rb/rm" && python3 -I "$T/🐍️decoder-ownership-law.py" "$HOME/.rb/rm" || exit 1
run() {
  SEMIO_UNIT_CACHE_REMOTE=off CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}" SEMIO_REPO_SELF_REINSTALL=off sh "$T/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$G/b\"" --config "build.build-dir=\"$G/b\"" test "$@"
}
run --manifest-path "$HOME/.rb/rm/$value/📦️packages/🦀️rust/Cargo.toml" -p semio-framework-value-receiving --test turn-address-space > "$G/turn-capacity.log" 2>&1; echo value exit $?
run --manifest-path "$HOME/.rb/rm/$base/🧰️ops/📦️packages/🦀️rust/Cargo.toml" -p semio-plugin-runtime-ops --features original-actor-context-testing --test original-surface-view-read -- original_manifest_metadata > "$G/decoder-ownership.log" 2>&1; echo ops exit $?
if grep -q "could not compile\|failed to load manifest" "$G/turn-capacity.log" "$G/decoder-ownership.log"; then n=0; for f in $files; do n=$((n+1)); cp "$backup/$n" "$HOME/.rb/rm/$f"; done; echo restored rm; fi
for log in "$G/turn-capacity.log" "$G/decoder-ownership.log"; do grep -a -A8 "^error\[\|^error:\|panicked at\|^test \|^test result" "$log" | grep -a -v "^ *|\| - \| + \|^warning" | grep -a -A3 "^error\|panicked\|^test" | grep -v "schema close" | cut -c1-900 | head -40; done
