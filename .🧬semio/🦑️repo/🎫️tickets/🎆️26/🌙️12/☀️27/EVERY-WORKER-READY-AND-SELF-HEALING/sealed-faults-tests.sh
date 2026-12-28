#!/usr/bin/env bash
# Runs every test file of the stage in one `repo stage test`, so the overlay is prepared once; the exit code is that of the run.
set -uo pipefail
export SEMIO_REPO_SELF_REINSTALL=off
T="$(cd "$(dirname "$0")" && pwd)"
S="$HOME/.local/share/semio"
L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library'
A="$L/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers"
B="$L/🏗️build/🏛️sealed"
python3 -I "$T/sealed-faults-compose.py" || exit 100
cd /Users/ueli/Documents/semio || exit 100
nice -n 15 repo stage test "$S/sealed-faults-check-stage" --language en -- \
 "$A/🧯️faults/🧪️tests/🟦️.ts" \
 "$B/🧯️faults/🧪️tests/🟦️.ts" \
 "$A/🧭️sites/🧪️tests/🧮️inputs/🟦️.ts" \
 "$A/🧭️sites/🧪️tests/🟦️.ts" \
 "$A/🧭️sites/🧪️tests/🚪️entry-sites/🟦️.ts" \
 "$A/🧪️tests/🚪️entry-sites/🟦️.ts" \
 "$A/🧪️tests/🗂️site-rows/🟦️.ts" \
 "$A/🧪️tests/🧭️closure-law/🟦️.ts" \
 "$B/🧪️tests/🧷️capture-origin/🟦️.ts" \
 "$B/🧪️tests/🛑️blocked-reason/🟦️.ts" \
 "$B/🧪️tests/🛟️last-proven/🟦️.ts" \
 "$B/🧪️tests/🔭️named-exports/🟦️.ts" \
 "$B/🧪️tests/🧬️policy/🟦️.ts" \
 "$B/🧪️tests/🗂️store/🟦️.ts" \
 "$B/🧪️tests/📏️closure/🟦️.ts" \
 "$L/⚡️caching/🗂️suites/🧪️tests/🟦️.ts" \
 "$L/🏗️build/🗂️suites/🧪️tests/🟦️.ts"
