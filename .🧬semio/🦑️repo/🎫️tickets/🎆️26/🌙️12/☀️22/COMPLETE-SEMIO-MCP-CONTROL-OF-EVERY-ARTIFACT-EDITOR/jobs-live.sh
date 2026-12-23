#!/bin/sh
# 💼️ Runs jobs-live.mjs with the Node that runs edit.mjs: sh jobs-live.sh <own absolute folder> <location file> <catalog> <gateway>.
# The MCP SDK comes from the build copy through a link that lasts only as long as the run, unless the ticket already resolves it.
cd /Users/ueli/Documents/semio || exit 1
T="$PWD/$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"
N="$(ls -d "$HOME"/.local/share/semio/node/*/bin/node | head -1)"
made=""
if [ ! -e "$T/node_modules/@modelcontextprotocol/sdk" ] && [ ! -e "$PWD/node_modules/@modelcontextprotocol/sdk" ]; then
  mkdir -p "$T/node_modules" && ln -sfn "$PWD/.cache/native-mcp/src/node_modules/@modelcontextprotocol" "$T/node_modules/@modelcontextprotocol" && made=1
fi
"$N" "$T/${SCRIPT:-jobs-live.mjs}" "$@"; code=$?
[ -z "$made" ] || { rm "$T/node_modules/@modelcontextprotocol"; rmdir "$T/node_modules"; }
exit "$code"
