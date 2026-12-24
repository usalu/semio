#!/bin/sh
# 🔁️ Waits for the queued DAG host run, rasterizes its sheets, then runs the DAG model tests: one Rust run at a time.
here=$(cd "$(dirname "$0")" && pwd)
until grep -q '^EXIT' "$here/🗑️generated/rust-local/levels.log"; do sleep 30; done
cp "$here/🗑️generated/rust-local/levels.log" "$here/🗑️generated/levels/host.log"
cd /Users/ueli/Documents/semio || exit 2
[ -d "$here/🗑️generated/levels/svg" ] && repo tools exec --light node -- "$here/levels-png.cjs" "$here/🗑️generated/levels/svg" "$here/🗑️generated/levels"
cd "$here" && sh rust-local-test.sh levels-model "🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/🕸️dag/🗃️model/📦️packages/🦀️rust/Cargo.toml" "semio-os-infinite-board-dag-model --features semio-os-infinite-board-dag-model/testkit"
