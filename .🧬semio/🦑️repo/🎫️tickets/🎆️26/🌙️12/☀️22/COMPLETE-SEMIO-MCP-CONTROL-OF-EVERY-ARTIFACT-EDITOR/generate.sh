#!/bin/sh
# 🧬️ Shell bindings, MCP schema mirrors and the gateway binary with plain Cargo: sh generate.sh [shell bindings path]
cd /Users/ueli/Documents/semio || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE-SEMIO-MCP-CONTROL-OF-EVERY-ARTIFACT-EDITOR"; S="$PWD/$T/🗑️generated/shared"
BUN="$(ls -d "$HOME"/Library/Caches/semio/runtimes/bun/90987a3a*/bun)"
[ -z "$1" ] || { SEMIO_TYPEGEN_OUT="$1" sh "$T/native-cargo.sh" test --offline -p semio-os-shell --lib schema::tests > "$S/generate-shell.log" 2>&1; code=$?; echo "shell exit $code"; grep -E "^test " "$S/generate-shell.log"; [ "$code" -eq 0 ] || exit 1; }
sh "$T/native-cargo.sh" test --offline --no-run --no-fail-fast $(grep semio-os-mcp "$T/crates-framework.txt" | sed "s/^/-p /") > "$S/generate-mcp.log" 2>&1; code=$?; echo "mcp exit $code"; python3 "$T/errors.py" "$S/generate-mcp.log" | head -60; [ "$code" -eq 0 ] || exit 1
B="$(ls -t .cache/native-mcp/t/debug/semio-os-mcp .cache/native-mcp/b/debug/build/semio-os-mcp/*/out/semio-os-mcp 2>/dev/null | head -1)"; [ -n "$B" ] || exit 1
"$B" schemas > "$S/schemas.json"; echo "schemas exit $? $(wc -c < "$S/schemas.json") bytes"
"$BUN" "$T/schema-mirror.mjs" "$S/schemas.json"
