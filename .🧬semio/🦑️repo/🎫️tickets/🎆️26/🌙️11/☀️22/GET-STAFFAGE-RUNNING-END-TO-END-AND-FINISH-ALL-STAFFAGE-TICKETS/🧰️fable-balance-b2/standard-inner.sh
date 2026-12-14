#!/bin/zsh
# 🧱️ The body of `standard.sh`, run inside its grant: standard-inner.sh <output folder> <id>…
source "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/REFIT-STAFFAGE-PEOPLE-OFF-THE-SILHOUETTE-GUARD-LIMIT/🧰️refit-D/env.sh"
P="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/ENGINE-NEUTRAL-3D-MODELS-FOR-EVERY-STAFFAGE/🧰️components-iou/measure.ts"
G="$1"; shift
for a in "$@"; do
  f="$(ls "$C"/*/"$a"/🔣️.json)"; h="$(shasum -a 256 < "$f" | cut -c1-16)"
  { echo "sha-256 $h"; (cd "$S/📦️packages/🟦️typescript" && timeout 1800 "$B" "$P" --poses "$a") } > "$G/$a-poses.txt" 2>&1
  echo "$a $h poses: exit $?, PASS $(grep -c ' PASS$' "$G/$a-poses.txt"), FAIL $(grep -c ' FAIL$' "$G/$a-poses.txt")"
  { echo "sha-256 $h"; timeout 1200 zsh "$A/run.sh" "$D/exact.ts" "$a" } > "$G/$a-exact.txt" 2>&1
  echo "$a exact: $(tail -1 "$G/$a-exact.txt" | cut -c1-200)"
  zsh "$D/prove.sh" "$a"
done
