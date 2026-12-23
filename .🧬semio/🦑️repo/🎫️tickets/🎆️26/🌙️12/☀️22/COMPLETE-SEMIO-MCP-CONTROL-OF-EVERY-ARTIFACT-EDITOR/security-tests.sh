#!/bin/sh
# 🔐️ One queue turn for the gateway security and reliability work: syncs the build copy, then tests every gateway crate and the shell.
# Queue it as: NATIVE_FIRST=1 NATIVE_MEMORY=2600 sh "$T/native-cargo.sh" --hold sh "$T/security-tests.sh"
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"
mkdir -p "$T/🗑️generated/shared"
python3 "$T/sync-mcp.py" || exit 1
packages=""
for name in $(sed -n 's/^name = "\(semio-os-mcp[a-z0-9-]*\)"$/\1/p' .cache/native-mcp/src/🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/*/📦️packages/🦀️rust/Cargo.toml .cache/native-mcp/src/🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📦️packages/🦀️rust/Cargo.toml | sort -u) semio-os-shell; do
  packages="$packages -p $name"
done
export NATIVE_FIRST=1 NATIVE_MEMORY=2600
exec python3 "$T/test-each.py" security-tests $(echo "$packages" | sed 's/ -p / /g')
