#!/bin/zsh
export SEMIO_REPO_SELF_REINSTALL=off
# Type check of reclaim-test-types-stage, banned-check first. Queue it through hub-slot.
export SEMIO_LAND_REMOTE=never
export SEMIO_LAND_RUST_REMOTE=never
T=${0:A:h}
python3 -I "$T/banned-check.py" "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🚨️emergency/🧽️reclaim/🧪️tests/🟦️.ts" || exit $?
exec zsh "$T/stage-types.sh" reclaim-test-types-stage
