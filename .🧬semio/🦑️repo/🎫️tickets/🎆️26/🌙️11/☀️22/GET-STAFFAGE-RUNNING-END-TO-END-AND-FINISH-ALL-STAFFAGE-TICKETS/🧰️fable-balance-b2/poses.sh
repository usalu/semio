#!/bin/zsh
# 🕺️ `measure.ts --poses` of the silhouette guard (every non-key pose at every authored scale) for catalog files as they are, one after the other inside one capacity grant of 1200 MB: poses.sh <label> <id>… writes `🗑️generated/fable-balance-b2/<id>-poses-<label>.txt` headed by the digest of the file and prints the counts.
K="${0:A:h}"; G="${K:h}/🗑️generated/fable-balance-b2"; mkdir -p "$G"
cd /Users/ueli/Documents/semio && repo capacity run --memory=1200 --language=en -- zsh -c '
source "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/REFIT-STAFFAGE-PEOPLE-OFF-THE-SILHOUETTE-GUARD-LIMIT/🧰️refit-D/env.sh"
P="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/ENGINE-NEUTRAL-3D-MODELS-FOR-EVERY-STAFFAGE/🧰️components-iou/measure.ts"
G="$1"; l="$2"; shift 2
for a in "$@"; do
  f="$(ls "$C"/*/"$a"/🔣️.json)"; o="$G/$a-poses-$l.txt"
  { echo "sha-256 $(shasum -a 256 < "$f" | cut -c1-16)"; (cd "$S/📦️packages/🟦️typescript" && timeout 1800 "$B" "$P" --poses "$a") } > "$o" 2>&1
  echo "$a poses: exit $?, PASS $(grep -c " PASS$" "$o"), FAIL $(grep -c " FAIL$" "$o")"
done' - "$G" "$@" 2>&1 | grep -v '^\[capacity\]\|^Run \|^Queued\|^Waiting\|^\[tools\]'
