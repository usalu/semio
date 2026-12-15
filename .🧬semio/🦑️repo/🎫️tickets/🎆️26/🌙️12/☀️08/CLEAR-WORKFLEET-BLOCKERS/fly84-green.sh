#!/bin/zsh
cd /Users/ueli/Documents/semio || exit 2
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS/🗑️generated/fly83"
L="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"
export SEMIO_LANGUAGE=en
for run in 1 2; do
 for f in "$L/🏗️build/🔬️typecheck/🧪️tests/🟦️.ts" "$L/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧪️tests/⏳️birth-wait/🟦️.ts" "$L/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/📍️placement/🧪️tests/🟦️.ts" "$L/🏗️build/🧰️tool-setup/🧪️tests/🟦️.ts" "$L/🏗️build/🧰️tool-setup/🧩️complete/🧪️tests/🟦️.ts" "$L/🏗️build/🕸️graph/📥️load/🧩️owner-halves/🧪️tests/🟦️.ts" "$L/🏗️build/🕸️graph/📥️inference/🔎️owner-discovery/🧪️tests/✂️split-halves/🟦️.ts" "$L/🏗️build/🕸️graph/📥️inference/🔎️owner-discovery/🧪️tests/🧩️command-halves/🟦️.ts"; do
  repo test-file "$f" > "$G/g-last.txt" 2>&1
  echo "run$run ${f#$L/} $(/usr/bin/grep -E '^ *[0-9]+ (pass|fail)$' "$G/g-last.txt" | tr -s ' \n' ' ')" >> "$G/green-ts.status"
  /usr/bin/grep -q '^(fail)' "$G/g-last.txt" && cp "$G/g-last.txt" "$G/green-fail-run$run-$(echo $f | md5 | cut -c1-6).txt"
 done
 for c in semio-framework-repo-cargo-unit-hashes semio-framework-repo-tool-report; do
  repo cargo --store=shared --configuration=prototype -- test -p $c > "$G/green-$c-$run.txt" 2>&1; echo "run$run $c rc=$? $(/usr/bin/grep -E '^test result' $G/green-$c-$run.txt | tr '\n' ' ' | cut -c1-120)" >> "$G/green-rs.status"
 done
 repo cargo --store=shared --configuration=prototype -- check -p semio-framework-repo-cli --lib > "$G/green-cli-$run.txt" 2>&1; echo "run$run repo-cli check rc=$?" >> "$G/green-rs.status"
done
echo DONE >> "$G/green-rs.status"
