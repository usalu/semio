#!/bin/zsh
cd /Users/ueli/Documents/semio || exit 2
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS/🗑️generated/fly83"
export SEMIO_LANGUAGE=en
slot() { while [ $(ps -o args= -ax | /usr/bin/grep -c "repo cargo --store") -ge 99 ]; do sleep 20; done; }
run() { name=$1; shift; slot; repo cargo --store=shared --configuration=prototype -- "$@" > "$G/g86-$name.txt" 2>&1; rc=$?; echo "$(date +%H:%M) $name rc=$rc $(/usr/bin/grep -E '^test result' $G/g86-$name.txt | /usr/bin/grep -v ' 0 passed; 0 failed' | tr '\n' ' ' | cut -c1-110) $(/usr/bin/grep -E '^error(\[|:)' $G/g86-$name.txt | head -1 | cut -c1-120)" >> "$G/g86.status"; }
run tiers test -p semio-framework-replica-tiers
run native test -p semio-framework-replica-native
run engine test -p semio-framework-replica-engine --test scenarios
run daemon test -p semio-framework-replica-daemon --lib
run attest test -p semio-framework-attest
run sidecars test -p semio-framework-replica-sidecars
run cli-reinstall test -p semio-framework-repo-cli --lib flight
run cli-check check -p semio-framework-repo-cli --lib --bins
run prelaunch test -p semio-framework-repo-prelaunch
run doctor check -p semio-framework-repo-doctor --tests
/Users/ueli/.local/bin/bun ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS/fly85-entry-law.ts" > "$G/g86-entry-law.txt" 2>&1; echo "$(date +%H:%M) entry-law rc=$? $(cat $G/g86-entry-law.txt | cut -c1-120)" >> "$G/g86.status"
echo DONE >> "$G/g86.status"
