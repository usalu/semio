#!/usr/bin/env bash
# Proof sequence, one cargo run at a time.
T=$(cd "$(dirname "$0")" && pwd); G="$T/🗑️generated"
"$T/am3d14-persist.sh" "$G/am3d14-70.log" 2500 --manifest-path "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml" --test editor-original-emission
"$T/am3d14-persist.sh" "$G/am3d14-71.log" 2500 --manifest-path "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml" --test editor-budgets
