#!/usr/bin/env bash
# Runs the ready tests that touch the disk check and the attempt count of a stage, one `repo stage test` for all, in one composition of the lower stages and `image-need-stage`; the exit code is that of the run, 100 when the composition cannot be built.
set -uo pipefail
export SEMIO_REPO_SELF_REINSTALL=off
T="$(cd "$(dirname "$0")" && pwd)"
S="$HOME/.local/share/semio"
D='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧪️tests'
Y="${D%/*}"
cd /Users/ueli/Documents/semio || exit 100
python3 -I "$T/ready-true-cause-compose.py" image-need-check-stage check-b7-2-rebased-stage image-need-stage ready-tests-repair-stage || exit 100
nice -n 15 repo stage test "$S/image-need-check-stage" --language en -- "$D/💽️disk-recovery/image-need-stage.test.ts" "$D/💽️disk-recovery/image-need.test.ts" "$D/💽️disk-recovery/🟦️.ts" "$D/✋️held-stages/🟦️.ts" "$D/🔁️resume/🟦️.ts" "$D/🔂️stage-attempts/🟦️.test.ts" "$D/🟦️.ts" "$D/🔄️refresh/🟦️.ts" "$D/🪫️backoff-inodes/🟦️.test.ts" "$Y/📦️dependency-capacity/🧪️tests/🟦️.ts" "$Y/🩹️degraded/🧪️tests/🟦️.ts" "$Y/🩹️degraded/🧪️tests/loop.test.ts"
