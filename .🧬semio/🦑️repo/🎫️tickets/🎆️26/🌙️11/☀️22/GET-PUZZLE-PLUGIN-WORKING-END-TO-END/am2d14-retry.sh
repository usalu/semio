#!/usr/bin/env bash
# 🔁 Retries the 2D unit lib run every 20 minutes until it actually ran (test result) or 3 hours passed.
T=$(cd "$(dirname "$0")" && pwd)
P="/home/deck/semio/✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/📦️packages/🦀️rust/Cargo.toml"
for n in 21 22 23 24 25 26 27 28 29; do
  bash "$T/am2d14-run.sh" $n --manifest-path "$P" --features testkit --lib
  grep -aq "^test result" "$T/🗑️generated/am2d14-$n.log" && { echo "ran $n" > "$T/🗑️generated/am2d14-retry.done"; exit 0; }
  sleep 1200
done
echo failed > "$T/🗑️generated/am2d14-retry.done"
