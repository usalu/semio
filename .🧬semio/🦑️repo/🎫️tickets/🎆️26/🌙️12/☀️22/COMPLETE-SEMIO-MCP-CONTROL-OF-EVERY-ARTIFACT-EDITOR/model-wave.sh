#!/bin/sh
# 🌊️ Builds the local model of every editor plugin, one queue turn per plugin so other builds can go in between, and goes on after a failure: sh model-wave.sh [plugin …]
# Watch 🗑️generated/editors/wave-status.txt: one line per package. native-models.mjs prunes a plugin's own units before it describes it and, like this script, waits while less than 14 GiB of disk are free.
# The coordinator gives the start signal. MODEL_SOURCE=<tree> names another source than .cache/native-mcp/sets/2/src.
cd /Users/ueli/Documents/semio || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE-SEMIO-MCP-CONTROL-OF-EVERY-ARTIFACT-EDITOR"
B="$HOME/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun"
E="$T/🗑️generated/editors"; status="$E/wave-status.txt"; mkdir -p "$E"
export MODEL_ROOM_GIB="${MODEL_ROOM_GIB:-15}" MODEL_DESCRIBE_GIB="${MODEL_DESCRIBE_GIB:-14}"
# The wave builds from the build copy, so that Cargo reuses its units (dep-info names absolute paths there). The copy is kept still: write-protected and stamped; a changed stamp stops the wave.
export MODEL_SOURCE="${MODEL_SOURCE:-$PWD/.cache/native-mcp/src}"
[ -d "$MODEL_SOURCE/🧰️framework" ] || { echo "stopped: the source is missing: $MODEL_SOURCE"; exit 1; }
list="$PWD/.cache/native-mcp/wave-protected.list"
stamp() { "$B" "$T/source-stamp.mjs" "$MODEL_SOURCE" "$PWD/.cache/native-mcp/source-stamp-cache.json"; }
free() { df -k . | awk 'NR==2 {printf "%d", $4/1048576}'; }
order="$*"
if [ -z "$order" ]; then
  # before the protection: measuring the unit graphs may still update a lockfile of the copy
  "$B" "$T/native-models.mjs" units > "$E/wave-units.log" 2>&1 || echo "$(date +%T) some unit graphs failed, see wave-units.log" >> "$status"
  order="$(sh "$T/wave-order.sh")"
fi
if [ -w "$MODEL_SOURCE/🧰️framework" ] || [ -s "$list" ]; then
  trap 'sh "$T/protect-source.sh" off "$MODEL_SOURCE" "$list"' EXIT
  trap 'exit 130' INT TERM HUP
  sh "$T/protect-source.sh" on "$MODEL_SOURCE" "$list" || { echo "stopped: the source could not be write-protected"; exit 1; }
fi
kept="$(stamp)"; [ -n "$kept" ] || { echo "stopped: no source stamp"; exit 1; }
# room for the night: the test and check builds in b/debug are rebuilt later; b/live stays for a quick gateway correction
debug="$PWD/.cache/native-mcp/b/debug"
if [ -d "$debug" ]; then
  if ps -axo command | grep -v grep | grep -qF "$debug" || lsof -n -Fn 2>/dev/null | grep -qF "$debug/"; then
    echo "$(date +%T) $debug is in use and stays" >> "$status"
  else
    rm -rf "$debug" && echo "$(date +%T) deleted $debug, $(free) GiB free" >> "$status"
  fi
fi
[ -n "$order" ] || { echo "stopped: no plugin order"; exit 1; }
WAVE_BUN="$B" node "$T/wave-run.mjs" "$MODEL_SOURCE" "$kept" $order || { echo "stopped: see $status"; exit 1; }
"$B" "$T/native-models.mjs" settle > "$E/wave-settle.log" 2>&1; echo "$(date +%T) $(tail -1 "$E/wave-settle.log")" >> "$status"
