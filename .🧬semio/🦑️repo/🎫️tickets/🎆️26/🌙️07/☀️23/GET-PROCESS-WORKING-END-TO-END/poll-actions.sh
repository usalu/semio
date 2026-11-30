#!/bin/zsh
# ⏳️ Waits up to N seconds for a run-actions.sh tag to finish and prints its status file.
G="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END/🗑️generated"
V=$1; N=${2:-160}
for i in $(seq 1 $((N/10))); do grep -q "all fail" $G/$V-actions-status.txt && break; sleep 10; done
cat $G/$V-actions-status.txt
