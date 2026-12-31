#!/bin/sh
# 🔐️ Proof of the kernel write lock, only on the hub (it needs a real copy with links to live). Start through hub-slot.py. Usage: sh prove-lock.sh red|green|wide
export BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 SEMIO_REPO_CHANGES=off SEMIO_LAND_REMOTE=never SEMIO_TEST_FILE_OFFLOAD=never SEMIO_REPO_SELF_REINSTALL=off NO_COLOR=1 SEMIO_REAL_LAUNCHD_TESTS=0; unset SEMIO_CAS_ROOT
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27"; D="$T/FAST-LANDINGS-AND-TESTS"; cd /Users/ueli/Documents/semio || exit 1
L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library'; F="$L/⚡️caching/💾️storage/🔒️enforcement/📦️budget"; K="$F/🚧️fence/🧯️machine-commands/🔒️kernel"; B="$L/🏗️build"; S="$HOME/.local/share/semio/stage-runs-cannot-write-to-live-stage"
case "$1" in
 red) S="$HOME/.local/share/semio/kernel-lock-red-CHECK-ONLY-stage"; set -- "$K/🔏️live-writes/🧪️tests/🪟️copy.test.ts";;
 green) set -- "$K/🔏️live-writes/🧪️tests/🪟️copy.test.ts" "$K/🧪️tests/🟦️.ts" "$K/🧪️tests/🚪️preload/🟦️.ts" "$F/🧪️tests/🧯️machine-commands/🟦️.test.ts" "$F/🧪️tests/🚧️live-state/🟦️.test.ts";;
 wide) set -- "$B/🚉️land/🎭️stage-run/🧪️tests/🟦️.ts" "$B/🚉️land/🧪️tests/🟦️.ts" "$B/🚉️land/🪟️overlay/🧪️tests/🙈️withheld/🟦️.ts" "$B/📸️snapshot/🧪️tests/🔗️linked-parent/🟦️.ts" "$B/🔬️test-file/🧪️tests/🟦️.ts" "$L/⚡️caching/🚀️bootstrap/📦️dependencies/🧾️generation/🧪️tests/🟦️.ts";;
 *) exit 2;; esac
sh "$T/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/no-write-to-live.sh" python3 -I "$D/stage-sum.py" "$(basename "$S")"
python3 -I "$T/EVERY-WORKER-READY-AND-SELF-HEALING/overlay-holds-stage.py" "$S" timeout --signal=TERM 2580 repo stage test "$S" --language=en -- "$@"
r=$?; echo "prove-lock exit $r $(date +%H:%M:%S)"; exit $r
