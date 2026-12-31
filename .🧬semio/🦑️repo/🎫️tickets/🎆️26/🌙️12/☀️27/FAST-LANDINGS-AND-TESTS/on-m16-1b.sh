#!/bin/sh
# 🛰️ The test files of 1b on g1-m16, on live with 1a. Never kill it.
D="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS"; cd /Users/ueli/Documents/semio || exit 1
B='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build'; T="$B/🌐️remote-execution/🧪️tests"
until python3 -I "$D/stages-fit-live.py" refusal-names-its-cause-stage | grep -q '^LIVE'; do sleep 10; done; date +%H:%M:%S
python3 -I "$D/../RAISE-DEMAND-AND-SPEED-OF-REMOTE-EXECUTION-AND-THE-REMOTE-CACHE/test-on-m16.py" "$HOME/.local/share/semio/workers-name-what-withholds-stage" "$T/📮️withheld/📣️optional.test.ts" "$T/📮️withheld/🟦️.ts" "$T/🧮️need-admission/🟦️.ts" "$T/🎟️lease/🟦️.ts" "$T/🏷️refusal-cause/🗣️sentence.test.ts" "$T/🏷️refusal-cause/🟦️.ts" "$T/🔎️why/🟦️.ts" "$T/🌐️fleet/🟦️.ts" "$T/🧿️refusal-facts/🟦️.ts"; echo "m16-1b exit $?"
