#!/bin/sh
# 🧊️ Proves the strict index and position contract from the frozen tree: overlays the dispatch files, then runs the whole shared batch.
# Rule for every run: never narrow the -p list, only the test filter.
# Output: 🗑️generated/rustB-frozen-live-core.txt
set -u
TICKET=$(cd "$(dirname "$0")" && pwd)
python3 -I "$TICKET/norm-frozen-apply-rustB.py" --dispatch || exit 2
RUSTB_OUTPUT=rustB-frozen-live-core.txt exec sh "$TICKET/run-rustB-frozen-shared.sh"
