#!/bin/sh
# 🧾️ The ToolRun receipt cover law in ~/.rb/rm under one build lock; lands the cover in rm and restores rm when it does not compile. Usage (repo root): sh <this file> <cover.py>
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
[ -n "$SEMIO_TICKET_BUILD_LOCKED" ] || { SEMIO_TICKET_BUILD_LOCKED=1 exec /usr/bin/lockf -k "$T/🗑️generated/build.lock" sh "$0" "$@"; }
export SEMIO_UNIT_CACHE_REMOTE=off
rel="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⏯️tool-run"
rm="$HOME/.rb/rm/$rel"
G="$T/🗑️generated/receipt-cover"
mkdir -p "$G"
cp "$rm/📒️driver-and-ledger/🦀️.rs" "$G/ledger.before.rs"
cp "$rm/🧵️instance/🔌️ref-reads-and-extension/🦀️.rs" "$G/ref-reads.before.rs"
for part in 🧫️fixtures 🧪️tests; do mkdir -p "$rm/📒️driver-and-ledger/$part"; cp "$rel/📒️driver-and-ledger/$part/"*.* "$rm/📒️driver-and-ledger/$part/"; done
python3 -I "$1" "$HOME/.rb/rm" || exit 1
CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}" SEMIO_REPO_SELF_REINSTALL=off sh "$T/🐍️native-cargo.sh" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config build.incremental=false --config profile.dev.debug=false --config profile.test.debug=false --config "build.target-dir=\"$T/🗑️generated/b\"" --config "build.build-dir=\"$T/🗑️generated/b\"" --config 'resolver.feature-unification="workspace"' test -Z feature-unification --manifest-path "$HOME/.rb/rm/Cargo.toml" -p semio-plugin-tool-run --lib -- receipt_is_covered > "$G/law.log" 2>&1
echo "exit $?"
grep -E -A6 "^error|^test |panicked|test result" "$G/law.log" | cut -c1-300 | head -50
if grep -qE "^error|could not compile" "$G/law.log"; then cp "$G/ledger.before.rs" "$rm/📒️driver-and-ledger/🦀️.rs"; cp "$G/ref-reads.before.rs" "$rm/🧵️instance/🔌️ref-reads-and-extension/🦀️.rs"; touch "$rm/📒️driver-and-ledger/🦀️.rs" "$rm/🧵️instance/🔌️ref-reads-and-extension/🦀️.rs"; echo "rm restored"; fi
