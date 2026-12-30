#!/bin/sh
export SEMIO_LAND_REMOTE=never SEMIO_LAND_RUST_REMOTE=never SEMIO_REPO_CHANGES=off
# 🎟️ The laws of the disk booking with the tests that use the admission, the new law against live's admission (must be red), then the types.
W='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity'; X="$HOME/.local/share/semio/local-builds-book-disk-stage"; P='🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/💽️disk-reservations/🧪️tests/🟦️.ts'
set -- "$W/💽️disk/🎟️booking/🧪️tests/🟦️.ts" "$W/💽️disk/🧪️tests/🟦️.ts" "$P"
for name in '🛠️setup' '🪆️nested' '🪶️light-cargo' '🪜️phases' '🛰️planned-grant' '🔁️preempt-rerun' '🛑️cancellation'; do for f in "$HOME/Documents/semio/$W/🧪️tests/$name/"*.ts; do [ -f "$f" ] && grep -q "bun:test" "$f" && set -- "$@" "${f#$HOME/Documents/semio/}"; done; done
repo stage test "$X" --language=en -- "$@"; echo "[check] tests: exit $?"
repo stage test "$HOME/.local/share/semio/local-builds-book-disk-RED-CHECK-stage" --language=en -- "$W/💽️disk/🎟️booking/🧪️tests/🟦️.ts"; echo "[check] red check (must be 1): exit $?"
node "$HOME/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/type-check-stage.ts" local-builds-book-disk-stage; echo "[check] types: exit $?"
