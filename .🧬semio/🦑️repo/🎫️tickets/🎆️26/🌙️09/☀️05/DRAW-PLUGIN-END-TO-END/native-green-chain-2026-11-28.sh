#!/bin/sh
# 🧪️ Runs the given Draw native crates (default: the remaining set) strictly one after another through the serial runner, then the workspace check.
cd "$(dirname "$0")" || exit 1
P=semio-s-artifact-draw-drawing
[ $# -eq 0 ] && set -- model-tests editor-commands-tests editor-tests-2 editor-interaction-tests scene-tests
for c in "$@"; do ./native-green-run-2026-11-28.sh "t-$c" test --no-fail-fast -p "$P-$c"; done
./native-green-run-2026-11-28.sh t-check check --workspace --all-targets
echo CHAIN-DONE >> 🗑️generated/g28.attempts
