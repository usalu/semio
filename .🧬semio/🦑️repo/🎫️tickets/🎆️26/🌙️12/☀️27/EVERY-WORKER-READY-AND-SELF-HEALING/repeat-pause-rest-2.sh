#!/bin/sh
# The other readiness tests that drive the loop, on repeat-pause-stage, part 2: nearest to the loop first.
cd /Users/ueli/Documents/semio || exit 2
export SEMIO_REPO_SELF_REINSTALL=off
R="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready"
set -- \
 "$R/📣️blocker-report/🧪️tests/🟦️.test.ts" \
 "$R/📦️dependency-capacity/🧪️tests/🟦️.ts" \
 "$R/🥵️host-starved/🧪️tests/🟦️.test.ts" \
 "$R/🦬️herd/🧪️tests/🟦️.ts" \
 "$R/🧪️tests/foreground.test.ts" \
 "$R/🧪️tests/green-disk.test.ts" \
 "$R/🧪️tests/💽️disk-recovery/🟦️.ts" \
 "$R/🧪️tests/🔩️bootstrap-refusal/🟦️.ts" \
 "$R/🧪️tests/🔷️tooling-compiler/🟦️.ts" \
 "$R/🧪️tests/🕳️disk-unknown/🟦️.ts" \
 "$R/🧪️tests/🧠️amnesia/🟦️.ts" \
 "$R/🧪️tests/🧩️provider-missing/🟦️.ts" \
 "$R/🧪️tests/🧮️early-admission/🟦️.ts" \
 "$R/🧪️tests/🧮️stage-need/🟦️.ts" \
 "$R/🧪️tests/🧮️units/🟦️.ts" \
 "$R/🧪️tests/🧷️failure-log/🟦️.ts" \
 "$R/🧪️tests/🩹️stale-launcher/🟦️.ts" \
 "$R/🧪️tests/🪫️backoff-inodes/🟦️.test.ts" \
 "$R/🧮️plan-funding/🧪️tests/🟦️.ts" \
 "$R/🧱️stage-quiet/🧪️tests/🔄️loop.test.ts" \
 "$R/🧲️fit/🧪️tests/🟦️.ts"
python3 -I "$(dirname "$0")/banned-check.py" "$@" || exit 75
nice -n 10 repo stage test "$HOME/.local/share/semio/repeat-pause-stage" --language en -- "$@"; a=$?
echo "repeat-pause-rest-2 exit $a"; exit $a
