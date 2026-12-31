#!/bin/sh
# 🧷️ The proof of point 8. Start through hub-slot.py. Usage: sh prove-fence.sh red|green   (red: the tests alone on live; green: the stage)
export BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 SEMIO_REPO_CHANGES=off SEMIO_LAND_REMOTE=never SEMIO_TEST_FILE_OFFLOAD=never SEMIO_REPO_SELF_REINSTALL=off NO_COLOR=1 SEMIO_REAL_LAUNCHD_TESTS=0; unset SEMIO_CAS_ROOT
cd /Users/ueli/Documents/semio || exit 1
sh "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/rebuild-if-moved.sh" || exit 6
B='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build'; D='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies'
# The first place in the queue goes to the more valuable stage, asked for by the main session on 30 December, 09:40: until its log exists, this step is that one.
O="$(dirname "$0")"; case "$O" in /*) ;; *) O=.;; esac; E="$O/🗑️generated/truth-green-empty.log"
if [ "$1" = green ] && [ ! -e "$E" ]; then echo "this place runs: prove-truth-green.sh empty, log $E"; exec sh "$O/prove-truth-green.sh" empty > "$E" 2>&1; fi
G="$D/🧾️generation/🧪️tests/🟦️.ts"; P="$D/💾️storage/🧪️tests/🏭️producer"; W="${D%/🚀️bootstrap/*}/💾️storage/🔒️enforcement/📦️budget/🧪️tests/🧷️own-options/🟦️.test.ts"
case "$1" in
 red) "$O/../FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/no-write-to-live.sh" python3 -I "$O/join-stages.py" fence-and-sentence-red-CHECK-stage fence-red-CHECK-ONLY-stage sentence-CHECK-ONLY-stage || exit 6; S="$HOME/.local/share/semio/fence-and-sentence-red-CHECK-stage"; set -- "$G" "$P/🔁️reuse/🟦️.ts" "$B/🌐️remote-execution/🧪️tests/🏷️refusal-cause/🗣️sentence.test.ts";;
 green) S="$HOME/.local/share/semio/producer-knows-the-fence-stage"; set -- "$G" "$P/🔁️reuse/🟦️.ts" "$W" "$P/📋️ready/🟦️.ts" "$P/📦️complete/🟦️.ts";;
 producers) S="$HOME/.local/share/semio/producer-knows-the-fence-stage"; set -- "$P/🔁️reuse/🟦️.ts" "$P/📋️ready/🟦️.ts" "$P/📦️complete/🟦️.ts";;
 *) exit 2;; esac
python3 -I "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/EVERY-WORKER-READY-AND-SELF-HEALING/overlay-holds-stage.py" "$S" timeout --signal=TERM 2580 repo stage test "$S" --language=en -- "$@"
r=$?; echo "prove-fence exit $r $(date +%H:%M:%S)"; exit $r
