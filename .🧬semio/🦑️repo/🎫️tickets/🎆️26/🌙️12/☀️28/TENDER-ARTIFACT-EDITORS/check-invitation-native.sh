#!/bin/sh
set -eu

root=$1
suite=$2
shift 2
ticket="$root/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️28/TENDER-ARTIFACT-EDITORS"

export CARGO_HOME="$root/.cache/b/r/m/cargo/home"
export CARGO_TARGET_DIR="$ticket/🗑️generated/native-hub"
cd /

if [ "$suite" = hub ]; then
    manifest="$root/🌎️hub/Cargo.toml"
else
    manifest="$root/✏️s/🔌️plugins/📑️tender/🗿️artifacts/$suite/📦️packages/🦀️rust/Cargo.toml"
fi

toolchain=$(rustup which --toolchain nightly-2026-07-20 cargo)
export PATH="$(dirname "$toolchain"):$PATH"
exec "$toolchain" test --manifest-path "$manifest" "$@"
