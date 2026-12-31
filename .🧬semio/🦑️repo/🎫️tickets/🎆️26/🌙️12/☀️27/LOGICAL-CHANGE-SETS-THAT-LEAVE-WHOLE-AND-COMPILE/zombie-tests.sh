#!/bin/sh
# usage: through hub-slot.py. The tests of process/identity over zombie-holder-stage.
cd "${0%/.🧬semio/*}" || exit 9
nice -n 10 repo --language=en stage test "$HOME/.local/share/semio/zombie-holder-stage" -- "🧰️framework/🔨️modules/🏃️process/🔖️identity/🧪️tests/🧟️zombie-grant/🟦️.ts" "🧰️framework/🔨️modules/🏃️process/🔖️identity/🧪️tests/🟦️.ts"; echo "ZOMBIE EXIT $?"
