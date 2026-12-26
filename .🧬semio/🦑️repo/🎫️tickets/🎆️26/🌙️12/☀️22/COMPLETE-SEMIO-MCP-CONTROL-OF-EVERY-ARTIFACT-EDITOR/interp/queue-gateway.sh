#!/bin/sh
# 🚪️ Once checks 30 and 31 are green: takes the law-build profile rows out of the interpreter clone again (the live profile
# would inherit them) and asks the wave for a gateway of its own, .cache/native-mcp/gateway-interp: sh queue-gateway.sh
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d "$PWD"/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; clone="$PWD/.cache/native-mcp/interp-src"
python3 - "$clone/Cargo.toml" <<'PY'
import re, sys
text = open(sys.argv[1], encoding="utf-8").read()
text = re.sub(r"\n\[profile\.dev\.package\.semio-plugin-interpreter(-instance|-numeric)?\]\nopt-level = 3\ncodegen-units = 1\ndebug-assertions = false\noverflow-checks = false\n", "", text)
open(sys.argv[1], "w", encoding="utf-8").write(text)
PY
mkdir -p "$T/🗑️generated/editors/gateway-request"; echo "$clone" > "$T/🗑️generated/editors/gateway-request/interp"; echo queued
