#!/bin/sh
# usage: through hub-slot.py. The disk image test over m03-idle-images-stage. The two tests below 🏢️semio-tech/📕️norms cannot run over a stage: the overlay holds only the manifests of 🏢️semio-tech.
cd "${0%/.🧬semio/*}" || exit 9
nice -n 10 repo --language=en stage test "$HOME/.local/share/semio/m18-packed-protocol-stage" -- "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🧪️tests/🪟️notice/🟦️.test.ts" "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🧪️tests/deferred-load-protocol.test.ts"; echo "PROTOCOL EXIT $?"
