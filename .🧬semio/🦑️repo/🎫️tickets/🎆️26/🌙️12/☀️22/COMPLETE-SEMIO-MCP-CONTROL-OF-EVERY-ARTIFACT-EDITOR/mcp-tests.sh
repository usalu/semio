#!/bin/sh
# 🧪️ Runs Rust tests with plain Cargo and prints each failure with its reason: sh mcp-tests.sh <log name> <cargo test arguments>
cd /Users/ueli/Documents/semio || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE-SEMIO-MCP-CONTROL-OF-EVERY-ARTIFACT-EDITOR"; L="$T/🗑️generated/shared/native-$1.log"; shift
sh "$T/native-cargo.sh" test --offline --no-fail-fast "$@" > "$L" 2>&1; echo "exit $?"
python3 "$T/errors.py" "$L"; grep -E "^test result|^test .*FAILED|memory guard ended" "$L" | cut -c1-200
python3 - "$L" <<'PY'
import re,sys
s=open(sys.argv[1],encoding='utf8',errors='replace').read()
for m in re.finditer(r"thread '([^']+)' \(\d+\) panicked at ([^\n]+)\n(.*?)(?=\nnote: run with|\nstack backtrace|\n\n|\n---- |\nthread ')",s,re.S): print('##',m[1]); print(m[3][:1500])
PY
