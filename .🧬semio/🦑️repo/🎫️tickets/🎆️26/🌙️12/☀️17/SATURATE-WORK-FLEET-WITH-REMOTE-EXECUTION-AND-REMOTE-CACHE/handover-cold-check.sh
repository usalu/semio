#!/bin/bash
cd /Users/ueli/Documents/semio
T="$(cd "$(dirname "$0")" && pwd)"
G="$T/🗑️generated/handover"
mkdir -p "$G"
PE="$PWD/✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📦️packages/🦀️rust/Cargo.toml"
rm -rf "$G/target"
date -u +%s > "$G/check.start"
env -u SEMIO_SEALED_PARTITION_PIN -u SEMIO_SEALED_PARTITION_DIGEST -u SEMIO_SEALED_PARTITION_ROOT -u SEMIO_SEALED_WORKSPACE_ROOT repo cargo --store=shared --configuration=prototype -- check --manifest-path "$PE" --target-dir "$G/target" --config "build.rustflags=[\"--cfg\",\"semio_cold_handover_$(date +%s)\"]" --message-format short > "$G/check.log" 2>&1
echo $? > "$G/check.exit"
date -u +%s > "$G/check.end"
