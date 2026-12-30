#!/bin/sh
export SEMIO_LAND_REMOTE=never SEMIO_LAND_RUST_REMOTE=never SEMIO_REPO_CHANGES=off
# ✋️ The laws of the hold stage with their neighbours, then the types.
export SEMIO_REPO_SELF_REINSTALL=off
N='🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🧪️tests'; H='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/✋️holds'
U='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚀️bootstrap/⌨️cli/🧪️tests'
set -- "$N/✋️hold/🟦️.ts" "$U/🟦️.ts" "$H/📤️publication/🧪️tests/🟦️.ts" "$H/🧪️tests/🟦️.ts"
for name in '🐚️bash-three' '🚦️status' '🧰️toolchain' '🩹️dangling-links'; do for f in "$HOME/Documents/semio/$N/$name/"*.ts; do [ -f "$f" ] && set -- "$@" "${f#$HOME/Documents/semio/}"; done; done
repo stage test "$HOME/.local/share/semio/native-build-asks-the-hold-stage" --language=en -- "$@"; echo "[check] tests: exit $?"
node "$HOME/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/type-check-stage.ts" native-build-asks-the-hold-stage; echo "[check] types: exit $?"
