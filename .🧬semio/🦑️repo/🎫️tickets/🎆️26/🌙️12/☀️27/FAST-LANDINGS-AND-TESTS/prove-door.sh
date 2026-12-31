#!/bin/sh
# ✂️ The main test of the start code. Start through hub-slot.py. Usage: sh prove-door.sh one|seven   (one: the old single file on live, does it still end its own runner; seven: the split)
export BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 SEMIO_REPO_CHANGES=off SEMIO_LAND_REMOTE=never SEMIO_TEST_FILE_OFFLOAD=never SEMIO_REPO_SELF_REINSTALL=off NO_COLOR=1 SEMIO_REAL_LAUNCHD_TESTS=0; unset SEMIO_CAS_ROOT
# Order of the main session, 30 December, 15:02: 1a comes right after the fence. Until its log exists, this earlier place in the queue runs 1a; the split queues again later.
O="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS"; E="$O/🗑️generated/1a-green.log"
[ "$1" = seven-files ] && { shift; set -- seven "$@"; E=/dev/null; }
if [ "$1" = seven ] && [ ! -e "$E" ]; then echo "this place runs: prove-truth-green.sh scheduler, log $E"; exec env RUN_1A=1 sh "$O/prove-truth-green.sh" scheduler > "$E" 2>&1; fi
A="$O/🗑️generated/1a-alone.log"; if [ "$1" = one ] && [ ! -e "$A" ]; then echo "this place runs 1a alone, log $A"; exec sh "$O/prove-truth-green.sh" 1a > "$A" 2>&1; fi
cd /Users/ueli/Documents/semio || exit 1
sh=python3; $sh -I "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/stages-fit-live.py" start-door-test-in-seven-stage || exit 6
F='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🧪️tests'
case "$1" in
 one) S="$HOME/.local/share/semio/git-red-CHECK-ONLY-stage"; set -- "$F/🚦️trampoline/🟦️.ts";;
 seven) S="$HOME/.local/share/semio/start-door-test-in-seven-stage"; set -- "$F/🚪️sealed-door/🟦️.ts" "$F/🧷️explicit-promotion/🟦️.ts" "$F/🚦️trampoline/🟦️.ts" "$F/⏳️busy-install/🟦️.ts" "$F/📌️command-pins/🟦️.ts" "$F/🛟️recovery/🟦️.ts" "$F/🌱️readiness-stage/🟦️.ts" "🧰️framework/🔨️modules/🏃️process/🧪️testing/🎚️budget/🧪️tests/⏳️literal-deadlines/🟦️.ts";;
 *) exit 2;; esac
python3 -I "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/EVERY-WORKER-READY-AND-SELF-HEALING/overlay-holds-stage.py" "$S" timeout --signal=TERM 2580 repo stage test "$S" --language=en -- "$@"
r=$?; echo "prove-door exit $r $(date +%H:%M:%S)"; exit $r
