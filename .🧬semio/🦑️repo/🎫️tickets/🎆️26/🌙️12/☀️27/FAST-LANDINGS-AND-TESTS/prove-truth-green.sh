#!/bin/sh
# 🟢️ The truth stages joined: every file must end GREEN. Start through hub-slot.py. Usage: sh prove-truth-green.sh empty|affected|scheduler
export BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 SEMIO_REPO_CHANGES=off SEMIO_LAND_REMOTE=never SEMIO_TEST_FILE_OFFLOAD=never SEMIO_REPO_SELF_REINSTALL=off NO_COLOR=1 SEMIO_REAL_LAUNCHD_TESTS=0; unset SEMIO_CAS_ROOT
cd /Users/ueli/Documents/semio || exit 1
sh "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/rebuild-if-moved.sh" || exit 6
C='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching'; B='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build'; T="$B/🌐️remote-execution/🧪️tests"; case "$1" in
 empty) S="$HOME/.local/share/semio/empty-runs-are-red-stage"; set -- "$B/🔬️test-file/🧪️tests/🕳️nothing-ran/📮️answers.test.ts" "$B/🔬️test-file/🧪️tests/🕳️nothing-ran/🟦️.ts" "$B/🚉️land/🎭️stage-run/🛰️fleet/🧪️tests/🟦️.ts" "$B/🚉️land/🧪️tests/📌️pass-cut/🟦️.ts" "$B/🚉️land/🧪️tests/🧩️per-file/🟦️.ts" "$B/🚉️land/🧪️tests/🛑️fleet-circuit/🟦️.ts" "$B/🚉️land/🧪️tests/🩺️program-fault/🟦️.ts" "$B/🚉️land/🧪️tests/⏳️capacity-not-run/🟦️.ts" "$B/🚉️land/📒️baseline/🧪️tests/🟦️.ts" "$B/🚉️land/🎭️stage-run/🧪️tests/🟦️.ts" "$B/🔬️test-file/🧪️tests/🟦️.ts" "$B/🔬️test-file/🎯️affected/🧪️tests/🟦️.ts";;
 crates) S="$HOME/.local/share/semio/crate-search-joined-CHECK-stage"; set -- "$B/🔬️test-file/🧪️tests/file-shape-routes.test.ts" "$B/🔬️test-file/🧪️tests/🟦️.ts";;
 ends) S="$HOME/.local/share/semio/crate-search-joined-CHECK-stage"; set -- "$B/🔬️test-file/🧪️tests/🩺️program-end/🔚️endings.test.ts" "$B/🔬️test-file/🧪️tests/🩺️program-end/🟦️.ts" "$B/🔬️test-file/🧪️tests/🩺️program-end/🏃️run.test.ts" "$B/🔬️test-file/🧪️tests/🟦️.ts" "$B/🔬️test-file/🧪️tests/file-shape-routes.test.ts" "$B/🔬️test-file/🧪️tests/🕳️nothing-ran/🟦️.ts" "$B/🚉️land/🧪️tests/🩺️program-fault/🟦️.ts";;
 nx) S="$HOME/.local/share/semio/copies-have-their-own-nx-folder-stage"; set -- "$B/🚉️land/🪟️overlay/🔗️nx-installation/🧪️tests/🟦️.ts" "$B/🚉️land/🪟️overlay/🧪️tests/🙈️withheld/🟦️.ts" "$B/🚉️land/🎭️stage-run/🧪️tests/🟦️.ts" "$B/📸️snapshot/🧪️tests/🔗️linked-parent/🟦️.ts" "$B/🚉️land/🧪️tests/🟦️.ts";;
 nx-red) S="$HOME/.local/share/semio/nx-red-CHECK-ONLY-stage"; set -- "$B/🚉️land/🪟️overlay/🔗️nx-installation/🧪️tests/🟦️.ts";;
 ends-red) S="$HOME/.local/share/semio/endings-red-CHECK-ONLY-stage"; set -- "$B/🔬️test-file/🧪️tests/🩺️program-end/🔚️endings.test.ts";;
 affected) S="$HOME/.local/share/semio/empty-runs-are-red-stage"; set -- "$B/🔬️test-file/🎯️affected/🧪️tests/🟦️.ts";;
 scheduler) [ -z "$RUN_1A" ] && [ -e "$(dirname "$0")/🗑️generated/1a-green.log" ] && { echo "already run or running, see 1a-green.log"; exit 0; }; S="$HOME/.local/share/semio/scheduler-joined-CHECK-stage"; set -- "$T/🏷️refusal-cause/🗣️sentence.test.ts" "$T/🏷️refusal-cause/🟦️.ts" "$T/📮️withheld/📣️optional.test.ts" "$T/📮️withheld/🟦️.ts" "$T/🧮️need-admission/🟦️.ts" "$T/🧮️need-placement/🟦️.ts" "$T/🎟️lease/🟦️.ts" "$T/🔎️why/🟦️.ts" "$T/🧿️refusal-facts/🟦️.ts" "$T/🌐️fleet/🟦️.ts";;
 *) exit 2;; esac
python3 -I "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/EVERY-WORKER-READY-AND-SELF-HEALING/overlay-holds-stage.py" "$S" timeout --signal=TERM 2580 repo stage test "$S" --language=en -- "$@"
r=$?; echo "prove-truth-green exit $r $(date +%H:%M:%S)"; exit $r
