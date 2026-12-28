#!/usr/bin/env bash
# Runs every test file of the Cargo probe stage in one stage overlay: a fresh composition of the lower stages, the probe stage and the integration of the two shared files.
set -euo pipefail
export SEMIO_REPO_SELF_REINSTALL=off
T="$(cd "$(dirname "$0")" && pwd)"
S="$HOME/.local/share/semio"
B='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution'
R="$B/🛰️sidecar/🚦️ready"
rm -rf "$S/cargo-probe-check-stage"
python3 -I "$T/cargo-probe-compose.py"
python3 -I "$T/cargo-probe-integrate.py" "$S/cargo-probe-check-stage" "$S/b7-2-source-stage" "$S/ready-true-cause-stage"
python3 -I "$T/cargo-probe-oracle-check.py" "$S/cargo-probe-check-stage"
cd /Users/ueli/Documents/semio
nice -n 15 repo stage test "$S/cargo-probe-check-stage" --language en -- \
 "$R/🩹️degraded/🔬️probe/🦀️cargo/🧪️tests/🟦️.test.ts" \
 "$R/🩹️degraded/🧪️tests/🟦️.ts" \
 "$R/🩹️degraded/🧪️tests/🔬️probe.test.ts" \
 "$R/🩹️degraded/🧪️tests/loop.test.ts" \
 "$R/🧪️tests/✋️held-stages/🟦️.ts" \
 "$R/🩺️workers/🧪️tests/stored-workers.test.ts" \
 "$R/🩺️workers/🧪️tests/stored-presence.test.ts" \
 "$B/🚀️offload/🔬️checkout-test/🧭️replica/🪪️eligibility/🧪️tests/🟦️.ts"
