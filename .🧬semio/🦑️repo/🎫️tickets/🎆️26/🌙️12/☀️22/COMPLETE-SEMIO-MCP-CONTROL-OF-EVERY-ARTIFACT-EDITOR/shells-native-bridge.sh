#!/bin/sh
# 🔭️ The build half of shells-wgpu.sh, inside its turn: tests the offer admission and builds the native wgpu shell in the optimised profile of the live gateway.
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"
sh "$T/shells-hub.sh" offer-test test --no-fail-fast -p semio-os-mcp-foundation
set -- $(python3 -c 'import json;print("\n".join("--config=profile.live.package.%s.opt-level=%s"%(row["package"],row["optLevel"]) for row in json.load(open("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/📋️constraints/🔣️.json"))["groups"]["repository"]["native"]))')
sh "$T/shells-hub.sh" native-build build "$@" --keep-going -p semio-renderer-wgpu --features native-bin --bin semio-wgpu-native --profile live --config 'profile.live.inherits="dev"' --config 'profile.live.opt-level=1' --config 'profile.live.debug=false' --config 'profile.live.debug-assertions=false' --config 'profile.live.overflow-checks=false'
