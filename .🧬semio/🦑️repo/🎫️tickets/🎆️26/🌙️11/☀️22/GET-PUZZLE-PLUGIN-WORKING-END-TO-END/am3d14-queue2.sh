#!/usr/bin/env bash
T=$(cd "$(dirname "$0")" && pwd); G="$T/🗑️generated"
S="✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml"
D2="✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/📦️packages/🦀️rust/Cargo.toml"
D5="✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit-2/📦️packages/🦀️rust/Cargo.toml"
run(){ log=$1; shift; "$T/am3d14-persist.sh" "$log" 2500 "$@"; }
while kill -0 1181849 2>/dev/null; do sleep 20; done
run "$G/am3d14-93.log" --manifest-path "$S" --test editor-original-emission -- --nocapture
run "$G/am3d14-94.log" --manifest-path "$D2" --lib deleting_an_edged_handle_keeps_the_board_parseable -- --nocapture
run "$G/am3d14-95.log" --manifest-path "$D5" --lib
