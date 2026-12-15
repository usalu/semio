#!/bin/zsh
cd /Users/ueli/Documents/semio || exit 2
G=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS/🗑️generated/fly83"
export SEMIO_LANGUAGE=en SEMIO_REPO_SELF_REINSTALL=off
S="$G/g87g.status"; : > "$S"
R="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica"
i=0
for f in "$R/🥾️entry/🧪️tests/🟦️.ts" "$R/🥾️entry/🧪️tests/🧬️native.ts" "$R/🥾️entry/🧪️tests/🐕️liveness.ts" "$R/🥾️entry/🧪️tests/🔬️real-module.ts" "$R/🥾️entry/🧪️tests/🚪️gate.ts" "$R/🥾️entry/🧪️tests/🔁️restart-in-place/🟦️.ts" "$R/🥾️entry/🧪️tests/📌️last-good/🟦️.ts" "$R/🥾️entry/🧪️tests/📡️boot-channel/🟦️.ts" "$R/🥾️entry/🧪️tests/🪵️log/🟦️.ts" "$R/🥾️entry/🧪️tests/🍎️launcher-first/🟦️.ts" "$R/🧷️sidecars/🕸️mesh/🧪️tests/🟦️.ts"; do
  i=$((i+1)); repo test-file "$f" > "$G/g87g-$i.txt" 2>&1; echo "$(date +%H:%M) $i $(echo $f | sed 's#.*/\(.*/.*/.*\)$#\1#') rc=$? $(/usr/bin/grep -aE '^ *[0-9]+ (pass|fail)$' $G/g87g-$i.txt | tr '\n' ' ')" >> "$S"
done
repo typecheck --declarations --local > "$G/g87g-decl.txt" 2>&1; echo "$(date +%H:%M) typecheck-declarations rc=$? $(tail -3 $G/g87g-decl.txt | tr '\n' ' ' | cut -c1-200)" >> "$S"
echo DONE >> "$S"
