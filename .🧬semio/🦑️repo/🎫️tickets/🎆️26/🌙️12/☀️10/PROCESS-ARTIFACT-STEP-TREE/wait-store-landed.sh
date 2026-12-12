#!/bin/bash
# Waits until another agent's in-flight store refactor has landed (the operation-wire manifest exists and the store tree has been quiet for 15 minutes), then runs the remaining process3d test targets through run-retry.sh.
cd /Users/ueli/Documents/semio
S="🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store"
until [ -f "$S/🎮️one-item/📬️publication/📥️lifted/📦️packages/🦀️rust/Cargo.toml" ] && [ -z "$(find "$S" -newermt "-15 minutes" -type f 2>/dev/null | head -1)" ]; do sleep 60; done
echo "store landed $(date)"
cd ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/PROCESS-ARTIFACT-STEP-TREE"
exec ./run-retry.sh "$@"
