#!/bin/zsh
cd /Users/ueli/Documents/semio || exit 2
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS/🗑️generated/fly83"
export SEMIO_LANGUAGE=en
slot() { while [ $(ps -o args= -ax | /usr/bin/grep -c "repo cargo --store") -ge 7 ]; do sleep 20; done; }
run() { name=$1; shift; slot; repo cargo --store=shared --configuration=prototype -- "$@" > "$G/g85-$name.txt" 2>&1; rc=$?; echo "$(date +%H:%M) $name rc=$rc $(/usr/bin/grep -E '^test result' $G/g85-$name.txt | /usr/bin/grep -v ' 0 passed; 0 failed' | tr '\n' ' ' | cut -c1-110) $(/usr/bin/grep -E '^error(\[|:)' $G/g85-$name.txt | head -1 | cut -c1-120)" >> "$G/g85.status"; }
run tiers test -p semio-framework-replica-tiers
run engine test -p semio-framework-replica-engine --test scenarios
run daemon test -p semio-framework-replica-daemon --lib
run attest test -p semio-framework-attest
run sidecars test -p semio-framework-replica-sidecars
run unit-hashes test -p semio-framework-repo-cargo-unit-hashes
run tool-report test -p semio-framework-repo-tool-report
run cli test -p semio-framework-repo-cli --lib flight
run cli-check check -p semio-framework-repo-cli --lib --bins
run prelaunch test -p semio-framework-repo-prelaunch
run doctor check -p semio-framework-repo-doctor --tests
run job check -p semio-framework-job --tests
run crt check --keep-going --tests -p semio-os-store-document -p semio-plugin-commit-witness -p semio-renderer-wgpu-media-transfer -p semio-os-flow-host -p semio-plugin-testing-caller
/Users/ueli/.local/bin/bun ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS/fly85-entry-law.ts" > "$G/g85-entry-law.txt" 2>&1; echo "$(date +%H:%M) entry-law rc=$? $(cat $G/g85-entry-law.txt | cut -c1-120)" >> "$G/g85.status"
echo DONE >> "$G/g85.status"
