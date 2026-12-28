#!/bin/sh
# 🧪️ In one queue place: the fast type check of the shared check and the guard for moving alone, then type check and tests of all later stages.
# Usage, from the checkout root: sh second-guards-check.sh
export SEMIO_REPO_SELF_REINSTALL=off
here=$(dirname "$0"); out="$here/🗑️generated/move-guard"
node --max-old-space-size=8192 "$here/../FAST-LANDINGS-AND-TESTS/type-check-stage.ts" --no-importers partition-use-stage partition-move-guard-stage > "$out/typecheck-2.log" 2>&1; echo "$(date +%H:%M:%S) type check of the two alone exit $?" >> "$out/result.txt"
sh "$here/fast-check.sh" "$HOME/.local/share/semio/rce-second-guards-check-stage" "$here/second-guards-tests.txt" "$here/🗑️generated/second-guards"
