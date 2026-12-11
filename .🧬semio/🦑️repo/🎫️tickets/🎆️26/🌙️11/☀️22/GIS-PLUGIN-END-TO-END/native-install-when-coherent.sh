#!/bin/sh
# Waits until the live tiers schema and its reader agree (a peer edit is mid-flight otherwise), then runs the official native install once.
cd "$(dirname "$0")/../../../../../../.." || exit 2
P="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🎣️tiers"
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GIS-PLUGIN-END-TO-END"
until grep -q EchoRevertPolicy "$P/🧬️schema/🔣️.json" || ! grep -q ECHO_REVERT_POLICY_V1 "$P/🟦️.ts"; do sleep 5; done
SEMIO_OFFLOAD=never exec "$HOME/.local/bin/repo" run repo-mcp:install > "$T/🗑️generated/native-install3.out" 2>&1
