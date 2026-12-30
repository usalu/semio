#!/bin/sh
export SEMIO_REPO_CHANGES=off
export SEMIO_LAND_RUST_REMOTE=never
export SEMIO_LAND_REMOTE=never
export SEMIO_REPO_SELF_REINSTALL=off
# The joined readiness stage, second form (missing-file-cause plus stage-completion-adopted): one hub step, stage-completion first.
cd /Users/ueli/Documents/semio || exit 2
R="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready"
set -- "$R/🧪️tests/🧾️stage-completion/🟦️.ts" "$R/🧪️tests/🟦️.ts" "$R/⏸️repeat-pause/🧪️tests/🟦️.test.ts" "$R/⏸️repeat-pause/🧪️tests/🔄️loop.test.ts" "$R/🔬️stage-cause/🧪️tests/🟦️.test.ts" "$R/🧪️tests/🔬️stage-cause/🟦️.ts"
python3 -I "$(dirname "$0")/banned-check.py" "$@" || exit 75
python3 -I "$(dirname "$0")/overlay-holds-stage.py" "readiness-two-fixes-2-stage" timeout --signal=TERM 2580 nice -n 10 repo stage test "$HOME/.local/share/semio/readiness-two-fixes-2-stage" --language en -- "$@"; a=$?
echo "readiness two fixes 2 exit $a"; exit $a
