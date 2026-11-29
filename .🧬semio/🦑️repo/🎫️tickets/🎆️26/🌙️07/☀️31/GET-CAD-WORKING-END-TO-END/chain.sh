#!/bin/sh
# 🔗️ Build order after the running aec-building cargo (pid given): export it, then the hub (critical path), then the remaining extensions.
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd); cd "$here"
while kill -0 "$1" 2>/dev/null; do sleep 5; done
t=/Users/ueli/t/cad-wasm/wasm32-wasip2/prototype
[ -f $t/semio_s_plugin_cad_aec_building_component.wasm ] && cp $t/semio_s_plugin_cad_aec_building_component.wasm 🗑️generated/native-wasm/ && echo "exported semio_s_plugin_cad_aec_building_component.wasm"
ONLY_HUB=1 ./native-wasm-build.sh
ONLY='semio-s-plugin-cad-spatial-shape-component semio-s-plugin-cad-aec-structure-component semio-s-plugin-cad-aec-energy-component' ./native-wasm-build.sh
