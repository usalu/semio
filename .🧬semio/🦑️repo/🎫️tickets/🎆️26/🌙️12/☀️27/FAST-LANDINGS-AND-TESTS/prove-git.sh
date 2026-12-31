#!/bin/sh
# 🔕️ The proof that git started by our tools asks no monitor. Start through hub-slot.py. Usage: sh prove-git.sh red|decide|green   (red: the behaviour test alone on live; green: the stage)
export BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 SEMIO_REPO_CHANGES=off SEMIO_LAND_REMOTE=never SEMIO_TEST_FILE_OFFLOAD=never SEMIO_REPO_SELF_REINSTALL=off NO_COLOR=1 SEMIO_REAL_LAUNCHD_TESTS=0; unset SEMIO_CAS_ROOT
cd /Users/ueli/Documents/semio || exit 1
sh "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/rebuild-if-moved.sh" || exit 6
P='🧰️framework/🔨️modules/🏃️process'; T="$P/🧰️tools"; L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library'; W="$T/🌿️git/🧪️tests/🔕️silent-monitor/🟦️.ts"
case "$1" in
 red) [ -z "$HUB_SLOT_FIRST" ] && grep -q "^prove-git exit 1" "$(dirname "$0")/🗑️generated/git-red-first.log" 2>/dev/null && { echo "already run first, see git-red-first.log"; exit 0; }; S="$HOME/.local/share/semio/git-red-CHECK-ONLY-stage"; set -- "$W";;
 decide) S="$HOME/.local/share/semio/git-asks-no-monitor-stage"; set -- "$W" "$T/🌿️git/🔕️monitor/🧪️tests/🟦️.ts" "$T/🌿️environment/🧪️tests/🟦️.ts";;
 green) echo "not run: the stage is live and live has gone on since; its neighbours are to be run on live alone"; exit 0; S="$HOME/.local/share/semio/git-asks-no-monitor-stage"; set -- "$W" "$T/🌿️git/🔕️monitor/🧪️tests/🟦️.ts" "$T/🌿️environment/🧪️tests/🟦️.ts" "$T/🧪️tests/🔌️funnel/🟦️.ts" "$T/🧪️tests/🏃️run/🟦️.ts" "$T/🧪️tests/📖️registry/🟦️.ts" "$T/🧪️tests/🔍️scan/🟦️.ts" "$L/🏗️build/🚉️land/🎭️stage-run/🐑️clone/🧪️tests/🟦️.ts" "$L/🏗️build/🔬️test-file/🧰️needs/🧪️tests/🌿️tracked-checkout/🟦️.ts" "$P/📦️artifacts/🏗️native-build/📏️path-envelope/📐️budget/🧪️tests/🟦️.ts" "$L/🧼️workspace-cleanup/🛡️ticket-output-guard/🧪️tests/🟦️.ts" "$L/🧼️workspace-cleanup/🔍️candidate-discovery/🧪️tests/🟦️.ts";;
 *) exit 2;; esac
python3 -I "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/EVERY-WORKER-READY-AND-SELF-HEALING/overlay-holds-stage.py" "$S" timeout --signal=TERM 2580 repo stage test "$S" --language=en -- "$@"
r=$?; echo "prove-git exit $r $(date +%H:%M:%S)"; exit $r
