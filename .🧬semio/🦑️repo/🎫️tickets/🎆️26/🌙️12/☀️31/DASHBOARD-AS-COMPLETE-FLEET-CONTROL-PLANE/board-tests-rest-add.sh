#!/bin/zsh
# ➕️ Puts the 12 further tests that touch `board-in-small-files-stage` into the light line as 12 runs of one file each. Only `fast-landings` starts it, in a gap it names.
O="${0:A:h}"; cd "${O%%/.🧬semio/*}" || exit 9
for t in \
 "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚧️import-gate/🧪️tests/🟦️.ts" \
 "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🔬️stage-cause/🧪️tests/🟦️.test.ts" \
 "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧪️tests/🔬️stage-cause/🟦️.ts" \
 "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧹️ticket-generated/🧪️tests/🟦️.ts" \
 "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/📣️divergence-report/🧪️tests/🟦️.test.ts" \
 "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/📣️stale-report/🧪️tests/🟦️.test.ts" \
 "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/📣️unpublished-report/🧪️tests/🟦️.test.ts" \
 "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛟️supervisor/🐕️activity-watchdog/🧪️tests/🟦️.ts" \
 "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛟️supervisor/🩺️ready-watchdog/🧪️tests/🟦️.ts" \
 "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🧩️change-group/⚖️settle/🧪️tests/🟦️.test.ts" \
 "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🧩️missing-half/🧪️tests/🟦️.test.ts" \
 "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🧩️not-live/🧪️tests/🟦️.test.ts" \
; do python3 -I "$O/../../☀️27/FAST-LANDINGS-AND-TESTS/light-keeper.py" add board-in-small-files-stage "$t" || exit 1; done
