#!/bin/sh
# 🚀️ live-gateway.sh with opt-level 3 also for the value, pack, job and actor crates on the path of a turn's output, which the authored profile
# rows leave at the profile's level 1. Same variables as live-gateway.sh (NATIVE_SOURCE, GATEWAY_OUT); host only, no source change.
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"
set -- $(python3 - "${NATIVE_SOURCE:-.cache/native-mcp/src}/Cargo.lock" <<'PY'
import re, sys
for name in re.findall(r'name = "(semio-framework-(?:value|pack|job|actor)[^"]*)"', open(sys.argv[1]).read()):
    print("--config=profile.live.package.%s.opt-level=3" % name)
PY
)
exec sh "$T/live-gateway.sh" "$@"
