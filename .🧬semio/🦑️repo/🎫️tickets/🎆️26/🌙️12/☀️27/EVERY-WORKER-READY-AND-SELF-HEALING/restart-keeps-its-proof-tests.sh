#!/bin/sh
export SEMIO_REPO_SELF_REINSTALL=off
S="$HOME/.local/share/semio/restart-keeps-its-proof-stage"
R="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready"
date; timeout -s INT -k 30 2400 repo --language=en stage test "$S" -- "$R/🎒️carried-proof/🧪️tests/🟦️.ts" "$R/🎒️carried-proof/🧪️tests/restart.test.ts" "$R/🩹️degraded/🧪️tests/loop.test.ts" "$R/🩹️degraded/🧪️tests/🟦️.test.ts" "$R/🩹️degraded/🧪️tests/🔬️probe.test.ts" "$R/🧪️tests/💓️liveness/🟦️.ts" "$R/🧪️tests/🚨️status-invalid/🟦️.ts" "$R/🧪️tests/🗃️store-writer/🟦️.ts" "$R/🧪️tests/🔁️resume/🟦️.ts" "$R/🧪️tests/🔄️refresh/🟦️.ts" "$R/🧷️lock-hold/🧪️tests/🔌️ports.test.ts" "$R/🧪️tests/🚪️entry-import/🟦️.ts"; echo "TESTS exit $?"; date
