#!/bin/sh
export SEMIO_LAND_REMOTE=never SEMIO_LAND_RUST_REMOTE=never SEMIO_REPO_CHANGES=off
# 🧪️ All test files of the switch to the native compiler, in the overlay of the stage; run from the repository root.
L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build'; T="$L/🔬️typecheck"; R="$L/🌐️remote-execution"; P='🧰️framework/🔨️modules/🏃️process'
E='🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🚒️edit-health/🧪️tests'
exec repo stage test "$HOME/.local/share/semio/typecheck-native-stage" --language=en -- \
 "$T/⚙️compiler/🧪️tests/🟦️.ts" "$T/🛂️capacity/🧪️tests/🟦️.test.ts" "$T/🔏️configuration/🧪️tests/🟦️.ts" "$T/🧪️tests/🟦️.ts" "$T/🏃️local/🧪️tests/🟦️.ts" \
 "$L/🛰️fleet-run/🧪️tests/🟦️.ts" "$L/📸️snapshot/🧊️frozen/🧪️tests/🟦️.ts" \
 "$R/🚀️offload/🔬️checkout-test/🧪️tests/🔮️need-and-wait/🟦️.ts" "$R/🧪️tests/🧮️need-admission/🟦️.ts" "$R/🧪️tests/🧮️need-placement/🟦️.ts" "$R/🧪️tests/🎟️lease/🟦️.ts" "$R/🚀️offload/🛰️remote-operation/🧪️tests/🟦️.ts" \
 "$P/🧰️tools/🧪️tests/📖️registry/🟦️.ts" "$P/🧰️tools/🧪️tests/🔎️resolve/🟦️.ts" \
 "$P/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/🏎️match/🟦️.test.ts" "$P/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/🟦️.ts" "$E/🟦️.ts" "$E/typescript-memory.test.ts"
