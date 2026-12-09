#!/usr/bin/env bash
# 🧪️ Runs the file-picker, inline and import-cancel constrained scenarios against one bridge copy, one after the other.
set -u
ticket=$(cd "$(dirname "$0")" && pwd); G=$ticket/🗑️generated; F=$1; tag=$2
export PUZZLE_LOCALE=de PUZZLE_OWNED_NODES=512
common=(--genesis --owned-material)
"$ticket/claude-rerun-scenario.sh" "$F" "$G/claude-$tag-fp.log" 's.puzzle.puzzle2d@1/*#editor' "${common[@]}" --owned-material-chunked --add-node --history-roundtrip --document-history-diagnostic --sqlite-replay --ingress-receipt-diagnostic > "$G/claude-$tag-fp.exit" 2>&1
"$ticket/claude-rerun-scenario.sh" "$F" "$G/claude-$tag-inline.log" 's.puzzle.puzzle2d@1/*#editor' "${common[@]}" --add-node --history-roundtrip --document-history-diagnostic --sqlite-replay --ingress-receipt-diagnostic > "$G/claude-$tag-inline.exit" 2>&1
"$ticket/claude-rerun-scenario.sh" "$F" "$G/claude-$tag-cancel.log" 's.puzzle.puzzle2d@1/*#editor' "${common[@]}" --cancel-material --ingress-receipt-diagnostic > "$G/claude-$tag-cancel.exit" 2>&1
echo done > "$G/claude-$tag.done"
