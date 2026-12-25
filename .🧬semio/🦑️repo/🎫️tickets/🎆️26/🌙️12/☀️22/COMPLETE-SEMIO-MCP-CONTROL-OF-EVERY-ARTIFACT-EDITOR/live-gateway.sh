#!/bin/sh
# 🏎️ Builds the gateway for live editor runs with optimised code: the debug build needs minutes for one action. sh live-gateway.sh; result: .cache/native-mcp/gateway-built (GATEWAY_OUT names another file, NATIVE_SOURCE another source); gateway-live names the newest verified set (take-set.sh)
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; L="$T/🗑️generated/editors/live-gateway.log"
# 🏎️ Per package the opt-level of the authored profile constraints. The measured trial rows join them with GATEWAY_SINGLE_UNIT=1 or for the output gateway-tuned.
set -- "$@" $(python3 -c 'import json,os;d=json.load(open("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/📋️constraints/🔣️.json"));tuned=os.environ.get("GATEWAY_SINGLE_UNIT")=="1" or os.environ.get("GATEWAY_OUT","").endswith("/gateway-tuned");rows=d["groups"]["repository"]["native"]+(d["trial"] if tuned else []);print("\n".join("--config=profile.live.package.%s.%s=%s"%(row["package"],key,row[name]) for row in rows for name,key in (("optLevel","opt-level"),("codegenUnits","codegen-units")) if name in row))')
sh "$T/native-cargo.sh" build "$@" --offline -p semio-os-mcp --bin semio-os-mcp --profile live --config 'profile.live.inherits="dev"' --config 'profile.live.opt-level=1' --config 'profile.live.debug=false' --config 'profile.live.debug-assertions=false' --config 'profile.live.overflow-checks=false' > "$L" 2>&1
code=$?
out="${GATEWAY_OUT:-.cache/native-mcp/gateway-built}"
# a gateway equal to an earlier one means Cargo saw no change: that is a failed build, not a result
if [ "$code" -eq 0 ]; then
  for old in .cache/native-mcp/gateway-*; do [ -f "$old" ] && [ "$old" != "$out" ] && cmp -s "$old" .cache/native-mcp/t/live/semio-os-mcp && { echo "error: identical to $old, nothing was rebuilt" >> "$L"; code=3; break; }; done
fi
[ "$code" -ne 0 ] || { cp .cache/native-mcp/t/live/semio-os-mcp "$out.next" && mv "$out.next" "$out"; }
echo "exit $code" >> "$L"; exit "$code"
