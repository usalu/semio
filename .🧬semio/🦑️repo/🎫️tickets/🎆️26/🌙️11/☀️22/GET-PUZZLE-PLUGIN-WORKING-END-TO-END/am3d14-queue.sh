#!/usr/bin/env bash
T=$(cd "$(dirname "$0")" && pwd); G="$T/🗑️generated"
S="✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml"
run(){ log=$1; shift; "$T/am3d14-persist.sh" "$log" 2500 "$@"; }
run "$G/am3d14-90.log" --manifest-path "$S" --test editor-original-emission -- --nocapture
run "$G/am3d14-91.log" --manifest-path "$S" --test editor-budgets world_relocate_on_nakagin -- --nocapture
run "$G/am3d14-92.log" --manifest-path "🧰️framework/🔨️modules/📡️replication/🎮️mutation/✏️edit/📦️packages/🦀️rust/Cargo.toml" --lib owned_heap_bytes
