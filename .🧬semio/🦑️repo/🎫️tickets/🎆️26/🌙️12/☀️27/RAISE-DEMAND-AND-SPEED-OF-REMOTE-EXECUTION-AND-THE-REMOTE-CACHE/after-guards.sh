#!/bin/sh
# 👁️ Records the live cache after the check of the partition guards and compares it with the state before the harmless test. Usage: sh after-guards.sh
here=$(dirname "$0"); out="$here/🗑️generated/after-landing"
python3 -I "$here/live-state-witness.py" "$out/guards-after.json"
python3 -I "$here/live-state-witness.py" "$out/test-file-before.json" "$out/guards-after.json" > "$out/guards-witness.txt"
