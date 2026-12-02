#!/bin/sh
cd "$(dirname "$0")/../../../../../../.." || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"
until grep -q '^DONE' "$T/🗑️generated/gate-sequential.txt" 2>/dev/null; do sleep 20; done
{ echo; echo "## Gate results"; echo; grep '^EXIT' "$T/🗑️generated/gate-sequential.txt" | sed 's/^/- /'; } >> "$T/capacity-unachievable-head.md"
