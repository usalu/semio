#!/bin/zsh
cd /Users/ueli/Documents/semio || exit 2
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS/🗑️generated/fly83"
export SEMIO_LANGUAGE=en SEMIO_REPO_SELF_REINSTALL=off
S="$G/g87d.status"
until /usr/bin/grep -q DONE "$G/g87.status" 2>/dev/null; do sleep 15; done
run() { name=$1; shift; repo cargo --store=shared --configuration=prototype -- "$@" > "$G/g87d-$name.txt" 2>&1; rc=$?; echo "$(date +%H:%M) $name rc=$rc $(/usr/bin/grep -aE '^test result' $G/g87d-$name.txt | head -4 | tr '\n' ' ') $(/usr/bin/grep -aE '^test .* FAILED' $G/g87d-$name.txt | head -6 | tr '\n' ' ')" >> "$S"; }
run capacity test -p semio-framework-capacity-decision -p semio-framework-capacity-run-admission -p semio-framework-capacity-run-request -p semio-framework-capacity-ledger -p semio-framework-repo-capacity-command -p semio-framework-repo-cargo-request
f="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧪️tests/🟦️.ts"
repo test-file "$f" > "$G/g87d-hostcap.txt" 2>&1; echo "$(date +%H:%M) bun host-capacity rc=$? $(/usr/bin/grep -aE '^ *[0-9]+ (pass|fail)$' $G/g87d-hostcap.txt | tr '\n' ' ')" >> "$S"
echo DONE >> "$S"
