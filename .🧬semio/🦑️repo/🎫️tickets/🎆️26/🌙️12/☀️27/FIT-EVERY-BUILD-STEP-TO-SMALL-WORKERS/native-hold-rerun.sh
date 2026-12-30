#!/bin/sh
export SEMIO_LAND_REMOTE=never SEMIO_LAND_RUST_REMOTE=never SEMIO_REPO_CHANGES=off
# ✋️ The corrected tests of the hold stage, then two of them on live without the stage, then the types.
export SEMIO_REPO_SELF_REINSTALL=off
M='🧰️framework/🛍️products/🦑️repo/🔨️modules'; N="$M/🔩️native/🥾️bootstrap/🧪️tests"; U="$M/📚️library/🏗️build/🚀️bootstrap/⌨️cli/🧪️tests/🟦️.ts"
repo stage test "$HOME/.local/share/semio/native-build-asks-the-hold-stage" --language=en -- "$N/✋️hold/🟦️.ts" "$N/🚦️status/🟦️.ts" "$U"; echo "[check] tests: exit $?"
repo test file "$N/🚦️status/🟦️.ts" --language=en; echo "[check] status on live: exit $?"
repo test file "$U" --language=en; echo "[check] cli on live: exit $?"
node "$HOME/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/type-check-stage.ts" native-build-asks-the-hold-stage; echo "[check] types: exit $?"
repo stage test "$HOME/.local/share/semio/native-build-asks-the-hold-stage" --language=en -- "$N/🧰️toolchain/🟦️.ts" "$N/🩹️dangling-links/🟦️.ts"; echo "[check] toolchain and links: exit $?"
