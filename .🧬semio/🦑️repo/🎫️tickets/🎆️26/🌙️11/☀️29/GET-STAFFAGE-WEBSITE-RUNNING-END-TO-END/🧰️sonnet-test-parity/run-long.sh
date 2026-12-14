#!/bin/bash
cd /Users/ueli/Documents/semio || exit 1
T="🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests"
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/GET-STAFFAGE-WEBSITE-RUNNING-END-TO-END/🗑️generated/sonnet-test-parity/long"
mkdir -p "$G"
lane() {
  for n in "$@"; do
    case "$n" in
      wasm) (cd "$T/../🔨️modules/📤️export/🖊️dwg/📦️packages/🦀️rust" && s=$(date +%s) && repo ./📜️script.ts wasm > "/Users/ueli/Documents/semio/$G/dwg-wasm-build.log" 2>&1; echo "exit $? secs $(( $(date +%s)-s ))" >> "/Users/ueli/Documents/semio/$G/dwg-wasm-build.log");;
      *) s=$(date +%s); timeout 2700 repo test-file --level=long "$T/$n/🥒️.feature" > "$G/$n.run.log" 2>&1; echo "exit $? secs $(( $(date +%s)-s ))" >> "$G/$n.run.log";;
    esac
  done
}
lane wasm 🧊️model-catalog-shard-1 🧊️model-catalog-shard-2 🧊️model-catalog-shard-3 🧊️model-catalog-shard-4 🧊️model-catalog-shard-5 🧊️model-catalog-shard-6 🧊️model-catalog-shard-7 🧊️model-catalog-shard-8 🧊️model-catalog 🎭️style-schema 🌊️flow-exports 🧊️chain-state 📑️multiview-sheet 🧊️axonometric-exports 🦴️lateral-rest
echo all-done > "$G/all-done"
