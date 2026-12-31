#!/bin/sh
# 🛰️ My small stages on g1-m16 by test-on-m16.py (remote-cache-exec), one file after the other, in the order of the main session. Never kill it: it holds marks for seconds. One log per step in 🗑️generated/m16-*.log.
D="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS"; H="$HOME/.local/share/semio"; cd /Users/ueli/Documents/semio || exit 1
M="$D/../RAISE-DEMAND-AND-SPEED-OF-REMOTE-EXECUTION-AND-THE-REMOTE-CACHE/test-on-m16.py"; B='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build'; C='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching'
run() { n="$1"; s="$2"; shift 2; { python3 -I "$D/stage-sum.py" "$s"; python3 -I "$M" "$H/$s" "$@"; echo "m16-$n exit $?"; python3 -I "$D/stage-sum.py" "$s"; } > "$D/🗑️generated/m16-$n.log" 2>&1; grep -E "HAND-OVER|^m16-" "$D/🗑️generated/m16-$n.log"; }
P="$C/🚀️bootstrap/📦️dependencies/💾️storage/🧪️tests/🏭️producer"
run fence producer-knows-the-fence-stage "$C/🚀️bootstrap/📦️dependencies/🧾️generation/🧪️tests/🟦️.ts" "$C/💾️storage/🔒️enforcement/📦️budget/🧪️tests/🧷️own-options/🟦️.test.ts"
run ends-red endings-red-CHECK-ONLY-stage "$B/🔬️test-file/🧪️tests/🩺️program-end/🔚️endings.test.ts"
run ends a-run-that-ends-itself-is-not-finished-stage "$B/🔬️test-file/🧪️tests/🩺️program-end/🔚️endings.test.ts" "$B/🔬️test-file/🧪️tests/🩺️program-end/🟦️.ts" "$B/🔬️test-file/🧪️tests/🩺️program-end/🏃️run.test.ts" "$B/🔬️test-file/🧪️tests/🟦️.ts" "$B/🔬️test-file/🧪️tests/🕳️nothing-ran/🟦️.ts" "$B/🚉️land/🧪️tests/🩺️program-fault/🟦️.ts"
run nx-red nx-red-CHECK-ONLY-stage "$B/🚉️land/🪟️overlay/🔗️nx-installation/🧪️tests/🟦️.ts"
run nx copies-have-their-own-nx-folder-stage "$B/🚉️land/🪟️overlay/🔗️nx-installation/🧪️tests/🟦️.ts" "$B/🚉️land/🪟️overlay/🧪️tests/🙈️withheld/🟦️.ts" "$B/🚉️land/🎭️stage-run/🧪️tests/🟦️.ts" "$B/📸️snapshot/🧪️tests/🔗️linked-parent/🟦️.ts"
run crates crate-search-joined-CHECK-stage "$B/🔬️test-file/🧪️tests/file-shape-routes.test.ts" "$B/🔬️test-file/🧪️tests/🟦️.ts"
