#!/bin/zsh
cd /Users/ueli/Documents/semio || exit 2
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS/🗑️generated/fly83"
export SEMIO_LANGUAGE=en SEMIO_REPO_SELF_REINSTALL=off
S="$G/g87.status"
until [ -f "$G/go87" ]; do sleep 15; done
run() { name=$1; shift; repo cargo --store=shared --configuration=prototype -- "$@" > "$G/g87-$name.txt" 2>&1; rc=$?; echo "$(date +%H:%M) $name rc=$rc $(/usr/bin/grep -aE '^test result' $G/g87-$name.txt | head -3 | tr '\n' ' ') $(/usr/bin/grep -aE '^test .* FAILED' $G/g87-$name.txt | head -6 | tr '\n' ' ')" >> "$S"; }
run engine-pkgs test -p semio-framework-replica-journal -p semio-framework-replica-engine-sets -p semio-framework-replica-engine-follow -p semio-framework-replica-state -p semio-framework-replica-book
run engine test -p semio-framework-replica-engine --test scenarios
run daemon test -p semio-framework-replica-daemon --lib
run attest test -p semio-framework-attest
run sidecars test -p semio-framework-replica-sidecars
run js-runtime test -p semio-framework-process-js-runtime
run capacity test -p semio-framework-capacity-decision -p semio-framework-capacity-run-admission -p semio-framework-capacity-run-request -p semio-framework-capacity-ledger -p semio-framework-repo-capacity-command
run prelaunch test -p semio-framework-repo-prelaunch
run cli-full test -p semio-framework-repo-cli --lib
run doctor check -p semio-framework-repo-doctor --tests
M="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree"
for f in "$M/🔁️replica/🥾️entry/🧪️tests/🟦️.ts" "$M/🔁️replica/🥾️entry/🧪️tests/📡️boot-channel/🟦️.ts" "$M/🎣️tiers/🧪️tests/🟦️.ts" "$M/🔁️replica/🧷️sidecars/🕸️mesh/🧪️tests/🟦️.ts" "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🚧️consent-blocked/🟦️.ts"; do
  repo test-file "$f" > "$G/g87-bun-$(basename $(dirname $f)).txt" 2>&1; echo "$(date +%H:%M) bun $(basename $(dirname $f)) rc=$? $(/usr/bin/grep -aE '^ *[0-9]+ (pass|fail)$' $G/g87-bun-$(basename $(dirname $f)).txt | tr '\n' ' ')" >> "$S"
done
/Users/ueli/.local/bin/bun ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS/fly85-entry-law.ts" > "$G/g87-entry-law.txt" 2>&1; echo "$(date +%H:%M) entry-law rc=$? $(tail -1 $G/g87-entry-law.txt)" >> "$S"
echo DONE >> "$S"
