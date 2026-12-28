#!/usr/bin/env bash
# Runs the three test files that are red with `image-need-stage` against the lower stages without it; the exit code is that of the run.
set -uo pipefail
export SEMIO_REPO_SELF_REINSTALL=off
T="$(cd "$(dirname "$0")" && pwd)"
R='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready'
python3 -I "$T/image-need-control-compose.py" || exit 100
cd /Users/ueli/Documents/semio || exit 100
nice -n 15 repo stage test "$HOME/.local/share/semio/image-need-control-stage" --language en -- "$R/📦️dependency-capacity/🧪️tests/🟦️.ts" "$R/🩹️degraded/🧪️tests/🔬️probe.test.ts" "$R/🧪️tests/🔄️refresh/🟦️.ts" "$R/🧪️tests/🟦️.ts"
