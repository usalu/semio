#!/bin/bash
cd /Users/ueli/Documents/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END"
G="$PWD/$T/🗑️generated/en1998-carve"
E="✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998"
M="$E/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot"
cmp -s "$M/🦀️.rs" "$G/model.orig.rs" || { echo "live model root changed: rerun carve.py first" >&2; exit 3; }
rm -rf "$G/stage"
repo land checkout "$G/stage" "$M/🦀️.rs" "$M/📦️packages/🦀️rust/Cargo.toml" "$E/Cargo.toml" "$E/Cargo.lock" "📋️build-owners.json" "✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock" "✏️s/🔌️plugins/📕️norm/🏭️bridge/Cargo.lock" "🌎️hub/Cargo.lock" "$E/📦️packages/🦀️rust/📜️script.ts" > /dev/null || exit 1
python3 "$T/en1998-carve/apply.py" "$G/stage"
