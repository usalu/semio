#!/bin/sh
# usage: HUB_SLOT_FIRST=1 through hub-slot.py. The tests and types of the lost changes that protect data.
cd "${0%/.🧬semio/*}" || exit 9
nice -n 10 repo --language=en stage test "$HOME/.local/share/semio/zombie-holder-stage" -- "🧰️framework/🔨️modules/🏃️process/🔖️identity/🧪️tests/🧟️zombie-grant/🟦️.ts" "🧰️framework/🔨️modules/🏃️process/🔖️identity/🧪️tests/🟦️.ts"; echo "ZOMBIE EXIT $?"
nice -n 10 repo --language=en stage test "$HOME/.local/share/semio/unknown-holders-stage" -- "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/♻️retire/🔄️rebirth/🧪️tests/🕳️unknown-holders/🟦️.test.ts" "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/♻️retire/🔄️rebirth/🧪️tests/🟦️.test.ts" "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/♻️retire/🧪️tests/holders.test.ts" "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/♻️retire/🧪️tests/open-files.test.ts"; echo "HOLDERS EXIT $?"
nice -n 10 repo --language=en stage typecheck $HOME/.local/share/semio/zombie-holder-stage; echo "zombie-holder TYPES EXIT $?"
nice -n 10 repo --language=en stage typecheck $HOME/.local/share/semio/unknown-holders-stage; echo "unknown-holders TYPES EXIT $?"
