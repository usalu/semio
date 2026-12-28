#!/bin/sh
export SEMIO_REPO_SELF_REINSTALL=off
# 🧪️ Tests of ~/.local/share/semio/asif-dependencies-stage in one run; start it through hub-slot.py from the repository root.
S=${1:-$HOME/.local/share/semio/asif-dependencies-stage}
N='🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage'
B='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget'
exec repo --language=en stage test "$S" -- "$N/🪪️backing/🧪️tests/🟦️.ts" "$B/📐️elastic/🧪️tests/🔶️asif-birth/🟦️.ts" "$N/🍎️image/🧪️tests/🔶️asif-persistent/🟦️.ts" "$N/🍎️image/🧪️tests/🔶️asif-rollback/🟦️.ts" "$N/🌐️platform/📋️contract/🧪️tests/♻️retirement-identity.test.ts" "$N/🧹️whole/🧪️tests/🟦️.ts" "$N/🧹️whole/🧪️tests/continuation.test.ts" "$N/🧱️fixed/🧪️tests/🟦️.ts" "$N/🧱️fixed/🧪️tests/📥️receipt/🟦️.ts" "$N/🧱️fixed/🎛️command/🧪️tests/🟦️.ts" "$N/🧹️cleanup/🎛️command/🧪️tests/🟦️.ts" "$N/🧹️cleanup/🎛️command/funded-creator.test.ts" "$N/🧹️cleanup/🎛️command/accepted-census.test.ts" "$N/🌐️platform/📋️contract/📂️mount/🧪️tests/📥️inspection/🟦️.ts" "$N/🌐️platform/📋️contract/📂️mount/🧪️tests/♻️retirement/🟦️.ts" "$N/📤️publication/📸️observation/🧪️tests/🟦️.ts" "$N/📤️publication/📚️witness/🧪️tests/🟦️.ts" "$B/🧪️tests/🟦️.ts" "$B/🧪️tests/host-independent-fit.test.ts" "$B/🧪️tests/host-fit.test.ts" "$B/🧪️tests/host-share.test.ts"
