#!/bin/sh
# 🧪️ One harmless test through `repo test-file` with the live cache recorded before and after.
# Usage, from the checkout root: sh harmless-test.sh <test file>
export SEMIO_REPO_SELF_REINSTALL=off
here=$(dirname "$0"); out="$here/🗑️generated/after-landing"
python3 -I "$here/live-state-witness.py" "$out/test-file-before.json"
repo test-file "$1" --language=en > "$out/test-file.log" 2>&1; echo "test-file exit $? $(date +%H:%M:%S)" | tee "$out/test-file.txt"
python3 -I "$here/live-state-witness.py" "$out/test-file-after.json"
python3 -I "$here/live-state-witness.py" "$out/test-file-before.json" "$out/test-file-after.json" | tee -a "$out/test-file.txt"
