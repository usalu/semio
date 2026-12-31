#!/bin/sh
# usage: HUB_SLOT_FIRST=1 through hub-slot.py. Tests and types of the orphan image sweep in one step (main, 30 December, 16:40), because g1-m16 took no test.
cd "${0%%/.🧬semio/*}" || exit 9
S=$HOME/.local/share/semio/orphan-images-known-holders-stage
nice -n 10 repo --language=en stage test $S -- "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🧟️orphan-images/🧪️tests/🟦️.ts" "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🥚️leaked-births/🧪️tests/🟦️.ts" "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🗜️image-compaction/🧪️tests/🟦️.ts"; echo "orphan-again TESTS EXIT $?"
nice -n 10 repo --language=en stage typecheck $S; echo "orphan-again TYPES EXIT $?"
