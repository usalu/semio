#!/bin/zsh
# 🧩️ Builds the lowpoly WebAssembly component for the browser page through the lane. Usage: build-component.sh <name starting with wasm>   Result: .cache/b/tmp/lowpoly-frozen/target/wasm32-wasip2/debug/semio_hub_lowpoly_component.wasm
exec zsh "${0:A:h}/lowpoly-native.sh" "$1" hub build --keep-going -p semio-hub-lowpoly-component --lib --target wasm32-wasip2 --config 'profile.dev.opt-level="s"' --config 'profile.dev.codegen-units=16' --config 'profile.dev.lto="off"' --config 'profile.dev.incremental=false' --config 'profile.dev.debug=0' --config 'profile.dev.strip="symbols"'
