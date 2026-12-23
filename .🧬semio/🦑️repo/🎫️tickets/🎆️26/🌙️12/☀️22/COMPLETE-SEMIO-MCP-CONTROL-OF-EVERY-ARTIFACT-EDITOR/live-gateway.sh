#!/bin/sh
# 🏎️ Builds the gateway for live editor runs with optimised code: the debug build needs minutes for one action. sh live-gateway.sh; result: .cache/native-mcp/gateway-built; gateway-live names the newest verified set (take-set.sh)
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; L="$T/🗑️generated/editors/live-gateway.log"
# 🏎️ The same per-package optimisation the repository's prototype profile applies to the owned interpreter, job and value crates.
set -- $(python3 -c 'import json;print("\n".join("--config=profile.live.package.%s.opt-level=%s"%(row["package"],row["optLevel"]) for row in json.load(open("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/📋️constraints/🔣️.json"))["groups"]["repository"]["native"]))')
sh "$T/native-cargo.sh" build "$@" --offline -p semio-os-mcp --bin semio-os-mcp --profile live --config 'profile.live.inherits="dev"' --config 'profile.live.opt-level=1' --config 'profile.live.debug=false' --config 'profile.live.debug-assertions=false' --config 'profile.live.overflow-checks=false' > "$L" 2>&1
code=$?
[ "$code" -ne 0 ] || { cp .cache/native-mcp/t/live/semio-os-mcp .cache/native-mcp/gateway-built.next && mv .cache/native-mcp/gateway-built.next .cache/native-mcp/gateway-built; }
echo "exit $code" >> "$L"; exit "$code"
