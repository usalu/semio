#!/bin/sh
# usage: through hub-slot.py. First the live tests of the gate as they stand (expected red), then the two stages.
cd "${0%/.🧬semio/*}" || exit 9
H="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity"; S="$HOME/.local/share/semio"
nice -n 10 repo --language=en stage test "$S/warden-uncovered-stage" -- "$H/🎫️gate/🚪️selection/🧪️tests/warden-admission.test.ts" "$H/🎫️gate/📖️status/🧪️tests/🟦️.ts" "$H/🧪️tests/🛡️warden-hold/🟦️.ts"; echo "A EXIT $? (warden-hold is expected red without the gate stage)"
nice -n 10 repo --language=en stage test "$S/gate-uncovered-stage" -- "$H/🎫️gate/🚪️selection/🧪️tests/warden-admission.test.ts" "$H/🧪️tests/🛡️warden-hold/🟦️.ts" "$H/🧪️tests/🪑️head-yield/🟦️.ts" "$H/🛡️warden/🧪️tests/🟦️.ts"; echo "B EXIT $?"
