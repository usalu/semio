#!/usr/bin/env bash
# Runs the readiness tests that read the probe definitions, on the lower stages plus `probe-own-packages-stage`, in one call; the exit code is that of the run.
set -uo pipefail
export SEMIO_REPO_SELF_REINSTALL=off
T="$(cd "$(dirname "$0")" && pwd)"
R='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready'
cd /Users/ueli/Documents/semio || exit 100
python3 -I "$T/ready-true-cause-compose.py" probe-own-packages-check-stage 5a8-1-stage round-record-5a8-stage b7-2-source-stage probe-own-packages-stage || exit 100
nice -n 15 repo stage test "$HOME/.local/share/semio/probe-own-packages-check-stage" --language en -- "$R/🩹️degraded/🧪️tests/🔬️probe.test.ts" "$R/🩹️degraded/🧪️tests/🟦️.ts" "$R/🩹️degraded/🧪️tests/🟦️.test.ts" "$R/🩹️degraded/🧪️tests/loop.test.ts"
