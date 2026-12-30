#!/bin/sh
# ⛓️ Full proof, silhouette gate, check CLI and publish of house candidates, one after another, each stopping at its first failure: sh chain.sh <slug>…
P="$(cd "$(dirname "$0")" && pwd)"; K="$(dirname "$P")"; R="$(cd "$K/../../../../../../.." && pwd)"
S="$R/🎓️teaching/🏛️architecture/🧍️staffage"; M="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11"
T="$M/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
G="$M/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️fable-houses"
B=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1); O="$P/🗑️generated/chain"; mkdir -p "$O"
for s in "$@"; do
  C="$K/assets/$s/🔣️.json"; H=$(shasum "$C")
  (cd "$T" && sh "$P/run.sh" "$B" r3-validate.ts --file "$C" --volumes) > "$O/$s.$$.txt" 2>&1; mv "$O/$s.$$.txt" "$O/$s.proof.txt"
  if ! grep -q '^VALID' "$O/$s.proof.txt" || grep -q '^INVALID' "$O/$s.proof.txt"; then echo "$s PROOF FAILED: $(grep -cE '^ *(ASSET|PRINT|VOLUME|VOLUMES)' "$O/$s.proof.txt") findings"; continue; fi
  (cd "$G" && sh "$P/run.sh" "$B" measure-asset-file.ts "$C") > "$O/$s.gate.txt" 2>&1
  if grep -qE 'FAIL|MISS' "$O/$s.gate.txt" || [ "$(grep -c PASS "$O/$s.gate.txt")" -lt 4 ]; then echo "$s GATE FAILED: $(grep -E 'FAIL|Worst|rror' "$O/$s.gate.txt" | head -3)"; continue; fi
  (cd "$S" && sh "$P/run.sh" "$B" "$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --file "$C") > "$O/$s.cli.txt" 2>&1
  if ! grep -q '✓' "$O/$s.cli.txt"; then echo "$s CHECK FAILED: $(tail -3 "$O/$s.cli.txt")"; continue; fi
  if [ "$H" != "$(shasum "$C")" ]; then echo "$s CHANGED during the proof, not published"; continue; fi
  (cd "$K" && "$B" publish.ts "$s") > "$O/$s.publish.txt" 2>&1
  if cmp -s "$C" "$S/🗂️catalog/🏠️houses/$s/🔣️.json"; then echo "$s PUBLISHED"; else echo "$s PUBLISH FAILED: $(tail -3 "$O/$s.publish.txt")"; fi
done
