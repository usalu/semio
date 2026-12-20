#!/bin/bash
H="$(cd "$(dirname "$0")" && pwd)"; R=/Users/ueli/Documents/semio
( "$H/play-job.sh" flow-wasm wasm32-unknown-unknown "$R/🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️component/📦️packages/🦀️rust/Cargo.toml" --lib
  "$H/play-job.sh" puzzle-wasm wasm32-unknown-unknown "$R/🌎️hub/🧩️compositions/🧩️puzzle/🧩️component/📦️packages/🦀️rust/Cargo.toml" --lib ) &
( "$H/play-job.sh" hub-subset wasm32-wasip2 "$R/🌎️hub/Cargo.toml" $(cat "$H/🗑️generated/play-indep/hub-subset.args") ) &
( "$H/play-independent-queue.sh" "$H/🗑️generated/play-indep/q1.list"; "$H/play-independent-queue.sh" "$H/🗑️generated/play-indep/q2.list" ) &
wait
echo STAGE1DONE >> "$H/🗑️generated/play-jobs/summary.txt"
