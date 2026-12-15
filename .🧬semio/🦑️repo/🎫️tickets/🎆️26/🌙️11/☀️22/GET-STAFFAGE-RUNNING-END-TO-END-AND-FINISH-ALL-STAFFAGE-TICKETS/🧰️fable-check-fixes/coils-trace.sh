#!/bin/sh
# Stage-by-stage stack trace of the copper coils instants that overflow the stack.
cd /Users/ueli/Documents/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS"
F="${1:-🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🧱️components/used-insulated-copper-coils/🔣️.json}"
repo tools exec bun -- "$T/🧰️fable-check-fixes/stack-trace.ts" "$F" pose reinstalled > "$T/🗑️generated/fable-check-fixes/trace-${2:-base}-reinstalled.txt" 2>&1
repo tools exec bun -- "$T/🧰️fable-check-fixes/stack-trace.ts" "$F" pose stored > "$T/🗑️generated/fable-check-fixes/trace-${2:-base}-stored.txt" 2>&1
