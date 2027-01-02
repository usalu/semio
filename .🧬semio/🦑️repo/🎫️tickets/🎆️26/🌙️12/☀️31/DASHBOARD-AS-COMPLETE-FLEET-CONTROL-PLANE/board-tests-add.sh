#!/bin/zsh
# ➕️ Puts the four test files of `board-in-small-files-stage` into the light line as four runs, so that they go one at a time. Only when `fast-landings` names the gap: a stage in `quiet-pass` starts at once, whatever the load of the hub.
O="${0:A:h}"; cd "${O%%/.🧬semio/*}" || exit 9; M="🧰️framework/🛍️products/🦑️repo/🔨️modules"; B="$M/🚧️blockers"
for t in "$B/🧪️tests/🧱️segments/🟦️.test.ts" "$B/🧪️tests/🔬️unit/🟦️.test.ts" "$B/🧪️tests/✂️text/🟦️.test.ts" "$M/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/📣️blocker-report/🧪️tests/🟦️.test.ts"; do python3 -I "$O/../../☀️27/FAST-LANDINGS-AND-TESTS/light-keeper.py" add board-in-small-files-stage "$t" || exit 1; done
