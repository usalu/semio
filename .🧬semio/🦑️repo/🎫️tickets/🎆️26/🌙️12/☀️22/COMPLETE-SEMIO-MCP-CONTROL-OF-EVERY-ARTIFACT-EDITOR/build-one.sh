#!/bin/sh
# 🎯️ Builds one plugin, lean, from a source tree in the next free turn, into a model folder of its own: sh build-one.sh <plugin> <tree> <name>. Result line in wave-status.txt, log model-<plugin>-<name>.log, model in .cache/native-mcp/local-models-<name>.
cd /Users/ueli/Documents/semio || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE-SEMIO-MCP-CONTROL-OF-EVERY-ARTIFACT-EDITOR"; E="$T/🗑️generated/editors"; began=$(date +%s)
[ -d "$2/🧰️framework" ] && [ -n "$3" ] || { echo "usage: build-one.sh <plugin> <tree> <name>"; exit 2; }
export MODEL_SOURCE="$2" MODEL_LEAN=1 MODEL_LOCAL="$PWD/.cache/native-mcp/local-models-$3" MODEL_OUT="$PWD/$T/🗑️generated/H-$3" AGAIN=--again NATIVE_NEXT="${NATIVE_NEXT:-1}" NATIVE_MEMORY="${NATIVE_MEMORY:-3700}"
mkdir -p "$MODEL_LOCAL" "$MODEL_OUT"
sh "$T/editors-queue.sh" "$3" "model:$1" > /dev/null 2>&1
log="$E/model-$1-$3.log"
if [ "$(tail -1 "$log")" = "exit 0" ] && find "$MODEL_LOCAL" -name '📦️actor.semio' | grep -q .; then r=ok; else r="ERROR $(grep -aE '^error|refused:|could not compile|cancelled' "$log" | head -1 | cut -c1-200)"; fi
echo "$(date +%T) $1 from ${2##*/} ($3): $r | $(( $(date +%s) - began )) s with the wait" >> "$E/wave-status.txt"
