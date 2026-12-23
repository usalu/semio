#!/bin/sh
# 📦️ The shell session's Rust work, one build after the other through the shared queue: sh shells-queue.sh <step …>; steps: transport gateway hub wgpu wasm
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"
for step in "$@"; do
  case "$step" in
    transport) sh "$T/shells-hub.sh" transport-test test -p semio-os-mcp-http-transport --lib ;;
    gateway) sh "$T/shells-hub.sh" gateway-build build -p semio-os-mcp --bin semio-os-mcp ;;
    hub) sh "$T/shells-hub.sh" hub-check-3 check --keep-going --manifest-path 🌎️hub/Cargo.toml ;;
    wgpu) sh "$T/shells-hub.sh" wgpu-test test --no-fail-fast -p semio-renderer-wgpu-agent-elements -p semio-renderer-wgpu-shell-frame-pumps ;;
    wasm) sh "$T/shells-hub.sh" wasm-check check --target wasm32-unknown-unknown -p semio-renderer-wgpu-component ;;
  esac
done
