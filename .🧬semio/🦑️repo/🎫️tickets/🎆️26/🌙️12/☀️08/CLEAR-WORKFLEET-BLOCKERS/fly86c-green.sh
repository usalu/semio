#!/bin/zsh
cd /Users/ueli/Documents/semio || exit 2
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS/🗑️generated/fly83"
export SEMIO_LANGUAGE=en
until /usr/bin/grep -q DONE "$G/g86.status"; do sleep 15; done
run() { name=$1; shift; repo cargo --store=shared --configuration=prototype -- "$@" > "$G/g86c-$name.txt" 2>&1; rc=$?; echo "$(date +%H:%M) $name rc=$rc $(/usr/bin/grep -aE '^test result' $G/g86c-$name.txt | head -3 | tr '\n' ' ') $(/usr/bin/grep -aE '^test .* FAILED' $G/g86c-$name.txt | head -6 | tr '\n' ' ')" >> "$G/g86c.status"; }
run daemon test -p semio-framework-replica-daemon --lib
run cli-full test -p semio-framework-repo-cli --lib
echo DONE >> "$G/g86c.status"
