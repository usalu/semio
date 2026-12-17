#!/usr/bin/env bash
# 🔁 unit-2 lib then cargo check --lib, sequentially.
T=$(cd "$(dirname "$0")" && pwd)
bash "$T/am2d14-run.sh" 33 --manifest-path "/home/deck/semio/✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit-2/📦️packages/🦀️rust/Cargo.toml" --features testkit --lib -- --test-threads=3
for i in 1 2 3 4 5 6; do bash "$T/am2d14-check.sh" "$T/🗑️generated/am2d14-34.log" 2500 --manifest-path "/home/deck/semio/✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/📦️packages/🦀️rust/Cargo.toml" --lib; tail -1 "$T/🗑️generated/am2d14-34.log" | grep -q "exit 75" || break; sleep 30; done
echo done > "$T/🗑️generated/am2d14-final.done"
