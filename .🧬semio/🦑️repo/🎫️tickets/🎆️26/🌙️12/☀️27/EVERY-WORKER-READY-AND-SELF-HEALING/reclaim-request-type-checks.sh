#!/bin/sh
# The types of the reclaim module and its caller, with reclaim-request-type-stage. No test: 🚨️emergency/🧽️reclaim/🧪️tests/🟦️.ts is on hold (it names tmutil; main session, 27 Dec).
cd /Users/ueli/Documents/semio || exit 2
export SEMIO_REPO_SELF_REINSTALL=off
S="$HOME/.local/share/semio/reclaim-request-type-stage"; E="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🚨️emergency/🧽️reclaim"
nice -n 15 repo stage typecheck "$S" --language en -- "$E/🟨️.d.mts" "$E/🧪️tests/🟦️.ts" "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts"; b=$?
echo "reclaim type check exit $b (no test run)"; [ $b -eq 0 ]
