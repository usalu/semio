#!/bin/sh
# 🧪️ Runs every Rust test target of the remodel Cargo workspace (lib tests and integration targets). Usage (repo root): sh <this file> [libtest args]
export SEMIO_UNIT_CACHE_REMOTE=off
exec sh ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🐍️cargo-all-test.sh" "$@"
