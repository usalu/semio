#!/bin/sh
# usage: through hub-slot.py. The disk image test over m03-idle-images-stage. The two tests below 🏢️semio-tech/📕️norms cannot run over a stage: the overlay holds only the manifests of 🏢️semio-tech.
cd "${0%/.🧬semio/*}" || exit 9
nice -n 10 repo --language=en stage test "$HOME/.local/share/semio/m03-idle-images-stage" -- "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🛌️idle/🧪️tests/🗜️images.test.ts"; echo "IMAGES EXIT $?"
nice -n 10 repo --language=en stage test "$HOME/.local/share/semio/gate-uncovered-stage" -- "🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🛡️warden-hold/🟦️.ts"; echo "GATE EXIT $?"
nice -n 10 repo --language=en stage test "$HOME/.local/share/semio/m18-packed-protocol-stage" -- "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🧪️tests/🪟️notice/🟦️.test.ts" "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🧪️tests/deferred-load-protocol.test.ts"; echo "PROTOCOL EXIT $?"
nice -n 10 repo --language=en stage test "$HOME/.local/share/semio/m03-cleanup-errors-stage" -- "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🧪️tests/committed-repair.test.ts" "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🧪️tests/🔗️bundle/🟦️.test.ts"; echo "CLEANUP EXIT $?"
nice -n 10 repo --language=en stage test "$HOME/.local/share/semio/half-sets-ask-aside-stage" -- "🧰️framework/🛍️products/🦑️repo/🔨️modules/🧩️half-sets/🧪️tests/🟦️.test.ts"; echo "ASIDE EXIT $?"
