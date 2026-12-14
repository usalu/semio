#!/bin/sh
# 🦀️ Rust parts of sets 2 to 8 (and 9 has none), one cargo run at a time, in the overlay f69int = live + sets 2,3,4,5,8,9.
# NOT RUN by lane BUD. Needs a free slot and at least 6 GiB free on the build volume. Deletes its own target folder at the end.
set -eu
LIVE=/Users/ueli/Documents/semio
OV=/private/tmp/claude-501/s/f69int
export CARGO_TARGET_DIR=/private/tmp/claude-501/s/f69cargo
export SEMIO_LANGUAGE=en SEMIO_AGENT=bud-f69
free=$(df -g /private/tmp | awk 'NR==2{print $4}'); [ "$free" -ge 6 ] || { echo "less than 6 GiB free"; exit 1; }
for p in 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission 🧰️framework/🔨️modules/🏃️process/🧬️record-schema; do [ ! -L "$OV/$p" ] || { echo "link: $p"; exit 1; }; done
sums() { shasum -a 256 "$LIVE/Cargo.toml" "$LIVE/Cargo.lock" "$LIVE/🧰️framework/Cargo.toml" "$LIVE/🧰️framework/Cargo.lock"; }
before=$(sums)
run() { echo "== cargo test $*"; (cd "$LIVE" && repo tools exec --cwd "$OV" cargo -- test --offline "$@"); }
# sets 3, 4, 5: decision crate, every suite (plan-lend, in-place-partial, growth-deadlock, head-growth and all older ones)
run -p semio-framework-capacity-decision
# sets 3, 8: gate crate (capacity-ledger; includes the record-schema module of set 8)
run -p semio-framework-capacity-ledger
# set 8: the other includer of record-schema
run -p semio-framework-agent-sessions
# set 2: lanes (after-grant tests module) and the repo cli crate (session claim and hooks modules)
run -p semio-framework-repo-cargo-lanes --lib after_grant
run -p semio-framework-repo-cli --lib session
after=$(sums)
[ "$before" = "$after" ] || { echo "LIVE CARGO FILES CHANGED"; exit 1; }
rm -rf "$CARGO_TARGET_DIR"
echo "done"
