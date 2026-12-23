#!/bin/sh
# 🧾️ Runs named editor build steps one after another, each with its own log: sh editors-queue.sh <round> <step> […]; steps: check, check-bim, gateway, model:<plugin>[+<plugin>…], models
cd /Users/ueli/Documents/semio || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE-SEMIO-MCP-CONTROL-OF-EVERY-ARTIFACT-EDITOR"; L="$T/🗑️generated/editors"; mkdir -p "$L"
B="$HOME/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun"
export NATIVE_FIRST=1 NATIVE_MEMORY="${NATIVE_MEMORY:-3700}"
round="$1"; shift
for step in "$@"; do
  log="$L/$(echo "$step" | tr ':+' '--')-$round.log"
  case "$step" in
    check) sh "$T/native-cargo.sh" check --offline --keep-going --manifest-path aggregate-without-bim/Cargo.toml;;
    check-bim) sh "$T/native-cargo.sh" check --offline --keep-going --manifest-path aggregate/Cargo.toml;;
    gateway) sh "$T/native-cargo.sh" build --offline -p semio-os-mcp;;
    model:*) sh "$T/native-cargo.sh" --hold "$B" "$T/native-models.mjs" local $AGAIN $(echo "${step#model:}" | tr + ' ');;
    models) sh "$T/native-cargo.sh" --hold "$B" "$T/native-models.mjs" local;;
  esac > "$log" 2>&1
  echo "exit $?" >> "$log"; echo "$step: $(tail -1 "$log")"
done
