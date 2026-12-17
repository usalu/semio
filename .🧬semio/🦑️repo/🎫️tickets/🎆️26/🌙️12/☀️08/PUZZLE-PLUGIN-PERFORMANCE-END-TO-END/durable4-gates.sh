#!/usr/bin/env bash
T="/home/deck/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/PUZZLE-PLUGIN-PERFORMANCE-END-TO-END"; G="$T/🗑️generated/durable4"; R="/home/deck/semio"
cd "$T"
export LANE=durable4
bash native-tests.sh "$G/g-contract.log" 4000 --manifest-path "$R/🧰️framework/🔨️modules/🌱️value/🎟️control/🧬️contract/📦️packages/🦀️rust/Cargo.toml"
bash native-tests.sh "$G/g-typed.log" 4000 --manifest-path "$R/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📦️packages/🦀️rust/Cargo.toml"
bash 🗑️generated/s2d/run.sh "$G/g-2d.log" 4000 --manifest-path "$R/✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/📦️packages/🦀️rust/Cargo.toml" --lib
bash native-tests.sh "$G/g-3d.log" 4000 --manifest-path "$R/✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml" --test editor-gestures
