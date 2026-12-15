#!/bin/zsh
cd /Users/ueli/Documents/semio || exit 2
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS/🗑️generated/fly81"
run() { name=$1; shift; echo "START $name $(date +%H:%M:%S)" >> "$G/chain.status"; SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- "$@" > "$G/$name.txt" 2>&1; echo "END $name rc=$? $(date +%H:%M:%S) $(/usr/bin/grep -h '^test result' "$G/$name.txt" | tr '\n' ' ')" >> "$G/chain.status"; }
run engine test -p semio-framework-replica-engine --test scenarios
run daemon test -p semio-framework-replica-daemon --lib
run apply test -p semio-framework-replica-apply
run tiers test -p semio-framework-replica-tiers
