#!/bin/zsh
# 📸️ The measures of a person before an edit, inside one capacity grant of 1200 MB: before.sh <id> [trial file] writes `🗑️generated/fable-balance-b2/<id>-poses-before.txt` (`measure.ts --poses` on the catalog file) and, with a trial file, `<id>-guard-trial.txt` (guard, `validateAsset` and sweep of `MR/measure.ts` on that file).
K="${0:A:h}"; G="${K:h}/🗑️generated/fable-balance-b2"; mkdir -p "$G"
cd /Users/ueli/Documents/semio && repo capacity run --memory=1200 --language=en -- zsh -c '
source "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/REFIT-STAFFAGE-PEOPLE-OFF-THE-SILHOUETTE-GUARD-LIMIT/🧰️refit-D/env.sh"
P="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/ENGINE-NEUTRAL-3D-MODELS-FOR-EVERY-STAFFAGE/🧰️components-iou/measure.ts"
f="$(ls "$C"/*/"$2"/🔣️.json)"
{ echo "sha-256 $(shasum -a 256 < "$f" | cut -c1-16)"; (cd "$S/📦️packages/🟦️typescript" && "$B" "$P" --poses "$2") } > "$1/$2-poses-before.txt" 2>&1; echo "poses before: exit $?, PASS $(grep -c " PASS$" "$1/$2-poses-before.txt"), FAIL $(grep -c " FAIL$" "$1/$2-poses-before.txt")"
[[ -n "$3" ]] && { (cd "$S/📦️packages/🟦️typescript" && "$B" "$M/measure.ts" "$3") > "$1/$2-guard-trial.txt" 2>&1; echo "guard trial: exit $?"; grep -E "silhouette:|validate:|sweep:|bbox" "$1/$2-guard-trial.txt" | cut -c1-300 }' - "$G" "$@" 2>&1 | grep -v '^\[capacity\]\|^Run \|^Queued\|^Waiting\|^\[tools\]'
