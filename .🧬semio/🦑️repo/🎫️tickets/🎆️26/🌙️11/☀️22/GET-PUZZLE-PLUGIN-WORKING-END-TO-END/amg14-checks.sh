#!/usr/bin/env bash
T="/home/deck/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END"; F="/home/deck/semio/🧰️framework"
i=0
for m in "$F/🛍️products/💻️os/🔨️modules/🏪️store/📬️paged-one-item" "$F/🔨️modules/📡️replication/🎮️mutation/✏️edit" "$F/🛍️products/💻️os/🔨️modules/🔌️plugin/⏯️tool-run" "$F/🔨️modules/🧵️job" "$F/🔨️modules/🌱️value" "$F/🔨️modules/🗣️dsl"; do
 i=$((i+1)); bash "$T/crate-split-check-ret.sh" "$T/🗑️generated/amg14-chk$i.log" 2400 --manifest-path "$m/📦️packages/🦀️rust/Cargo.toml" --all-targets
done
echo done > "$T/🗑️generated/amg14-chk-done"
