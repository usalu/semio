#!/bin/bash
# chain.sh "<letters> <mode> <asset>" …: proofs one after the other
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️30/PLANT-STAFFAGE-THROUGH-THE-SEASONS-WITH-HABITAT-AND-WEATHER-CONTROLS"
cd /Users/ueli/Documents/semio || exit 1
for job in "$@"; do set -- $job; echo "== $1 $2 $3"; "$T/proof.sh" "$1" "$2" "$3" 2>&1 | grep -v " ms, " | tail -30 | cut -c1-330; done
