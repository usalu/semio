#!/bin/sh
# 🧭️ The only queued runner of this ticket (never more than one admit.sh): waits until the heavy lock is free, then admission tests, the one-thread re-measurement of the six units, finally the link probes.
T=/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END
while [ -e /Users/ueli/t/cad-heavy.lock ]; do sleep 15; done
sh "$T/admission-tests.sh"
sh "$T/bound-chain.sh"
sed -i '' '/^while \[ "\$(wc/d' "$T/link-chain.sh" 2>/dev/null
sh "$T/link-chain.sh"
