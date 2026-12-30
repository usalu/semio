#!/bin/sh
export SEMIO_LAND_REMOTE=never SEMIO_LAND_RUST_REMOTE=never SEMIO_REPO_CHANGES=off
# ⏭️ Joins the queue with the two steps that made room for the hold stage, once that one has started.
T="$HOME/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS"
until grep -q "\[hub-slot\] started" "$T/🗑️generated/native-hold.log" 2>/dev/null; do sleep 5; done
"$T/queue-when-room.sh" "$T/🗑️generated/birth-test2.log" 4 repo stage test "$HOME/.local/share/semio/rust-partition-birth-stage" --language=en -- "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🌱️birth/🧪️tests/🟦️.ts" &
"$T/queue-when-room.sh" "$T/🗑️generated/typecheck-rust.log" 4 repo stage cargo "$HOME/.local/share/semio/typecheck-native-stage" --store=shared --configuration=prototype --language=en -- test --locked -p semio-framework-repo-typecheck-command &
wait
