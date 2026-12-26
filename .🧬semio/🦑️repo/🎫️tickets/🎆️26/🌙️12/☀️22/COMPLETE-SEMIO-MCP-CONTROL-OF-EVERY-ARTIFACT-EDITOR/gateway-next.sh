#!/bin/sh
# ⏭️ Builds one gateway from a source clone at the next free turn, ahead of the plugin build's own gaps: sh gateway-next.sh <name> <source>
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; S="$T/🗑️generated/editors/wave-status.txt"; started=$(date +%s)
rm -f "$T/🗑️generated/editors/gateway-request/$1"
if NATIVE_FIRST=1 NATIVE_NEXT=1 NATIVE_SOURCE="$2" GATEWAY_OUT="$PWD/.cache/native-mcp/gateway-$1" sh "$T/live-gateway.sh"; then word=ok; else word=failed; fi
echo "$(date +%T) gateway $1: $word $PWD/.cache/native-mcp/gateway-$1 | $(( $(date +%s) - started )) s with the wait" >> "$S"
