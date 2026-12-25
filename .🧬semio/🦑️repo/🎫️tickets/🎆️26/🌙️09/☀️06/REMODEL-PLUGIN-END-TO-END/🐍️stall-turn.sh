#!/bin/sh
# 🔁️ One build-and-run of the stall law inside a held build turn, with runtime diagnostics on. Usage (repo root): sh <this file>
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
export SEMIO_TICKET_BUILD_LOCKED=1 SEMIO_TICKET_RUN_STAGE="$(mktemp -d "$PWD/$T/🗑️generated/run.XXXXXX")"
date +%T
sh "$T/🐍️runtime-law.sh" x > "$T/🗑️generated/runtime-large.log" 2>&1 || { echo build failed; grep -A14 -E "^error" "$T/🗑️generated/runtime-large.log" | head -40 | cut -c1-300; exit 1; }
SEMIO_RUNTIME_DIAGNOSTICS="${SEMIO_RUNTIME_DIAGNOSTICS:-1}" python3 -I "$T/🐍️run-test-binaries.py" run "$SEMIO_TICKET_RUN_STAGE" _command --nocapture --test-threads=1 > "$T/🗑️generated/runtime-run.log" 2>&1
grep -E "^large command|^test |panicked|test result|still pending|^gate=|command silent" "$T/🗑️generated/runtime-run.log" | tail -30 | cut -c1-900
grep -A3 "stuck at row" "$T/🗑️generated/runtime-run.log" | cut -c1-1500
date +%T
