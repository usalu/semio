#!/usr/bin/env bash
T=$(cd "$(dirname "$0")" && pwd); G="$T/🗑️generated"
S="✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml"
"$T/am3d14-persist.sh" "$G/am3d14-96.log" 2500 --manifest-path "$S" --test editor-budgets world_relocate_on_nakagin -- --nocapture
