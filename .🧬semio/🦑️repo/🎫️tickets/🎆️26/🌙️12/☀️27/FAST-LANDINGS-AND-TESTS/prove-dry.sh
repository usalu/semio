#!/bin/sh
# 🫥️ Proof of land-dry-stage, TypeScript half. Start through hub-slot.py. Usage: sh prove-dry.sh red|green
export BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 SEMIO_REPO_CHANGES=off SEMIO_LAND_REMOTE=never SEMIO_TEST_FILE_OFFLOAD=never SEMIO_REPO_SELF_REINSTALL=off NO_COLOR=1 SEMIO_REAL_LAUNCHD_TESTS=0; unset SEMIO_CAS_ROOT
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27"; D="$T/FAST-LANDINGS-AND-TESTS"; cd /Users/ueli/Documents/semio || exit 1
L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library'; F="$L/⚡️caching/💾️storage/🔒️enforcement/📦️budget"; K="$F/🚧️fence/🧯️machine-commands/🔒️kernel"; B="$L/🏗️build"; S="$HOME/.local/share/semio/land-dry-stage"
case "$1" in
 red) S="$HOME/.local/share/semio/land-dry-red-CHECK-ONLY-stage"; set -- "$B/🚉️land/🗃️staging/🧪️tests/🟦️.test.ts" "$B/🚉️land/🧪️tests/🫥️dry-stage/🟦️.test.ts";;
 green) set -- "$B/🚉️land/🗃️staging/🧪️tests/🟦️.test.ts" "$B/🚉️land/🧪️tests/🫥️dry-stage/🟦️.test.ts" "$B/🚉️land/🧪️tests/🟦️.ts";;
 *) exit 2;; esac
sh "$T/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/no-write-to-live.sh" python3 -I "$D/stage-sum.py" "$(basename "$S")"
python3 -I "$T/EVERY-WORKER-READY-AND-SELF-HEALING/overlay-holds-stage.py" "$S" timeout --signal=TERM 2580 repo stage test "$S" --language=en -- "$@"
r=$?; echo "prove-dry exit $r $(date +%H:%M:%S)"; exit $r
