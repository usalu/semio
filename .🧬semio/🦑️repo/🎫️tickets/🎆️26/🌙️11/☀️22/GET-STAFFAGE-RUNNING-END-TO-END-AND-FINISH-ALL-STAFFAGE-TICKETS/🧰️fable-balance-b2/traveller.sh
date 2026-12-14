#!/bin/zsh
# 🧳️ The whole trial of the re-posed traveller inside one capacity grant of 1200 MB: traveller.sh <tilt °> <wheel behind m> builds `🗑️generated/fable-balance-b2/trial/traveller-with-rolling-suitcase.json` from the catalog file (`repose.ts`, the digest of the file as read in `….base`), puts the silhouette ops of lane REFIT-D on top (`refit.ts` with `ops/traveller-with-rolling-suitcase.json`) and writes beside it the guard with `validateAsset` and sweep, the unrounded shares, the gate over every subject, the pose rows, the balance scan, wheel and hand audit and the verdict of the check CLI on the copy.
K="${0:A:h}"; G="${K:h}/🗑️generated/fable-balance-b2"; mkdir -p "$G/trial"
cd /Users/ueli/Documents/semio && repo capacity run --memory=1200 --language=en -- zsh -c '
source "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/REFIT-STAFFAGE-PEOPLE-OFF-THE-SILHOUETTE-GUARD-LIMIT/🧰️refit-D/env.sh"
a=traveller-with-rolling-suitcase; f="$C/👤️humans/$a/🔣️.json"; t="$2/trial/$a.json"; p="$S/📦️packages/🟦️typescript"
shasum -a 256 < "$f" | cut -c1-16 > "$t.base"; rm -f "$t" "$t.ops"
(cd "$p" && "$B" "$1/repose.ts" "$f" "$t" "$3" "$4") > "$2/$a-repose.txt" 2>&1 || { tail -3 "$2/$a-repose.txt"; exit 1; }
zsh "$A/run.sh" "$D/refit.ts" "$a" --ops "$D/ops/$a.json" --in "$t" --out "$t.ops" > "$2/$a-ops.txt" 2>&1; echo "ops: exit $?, $(grep -c REFUSED "$2/$a-ops.txt") refused, $(grep -c "was " "$2/$a-ops.txt") shapes changed"
[[ -s "$t.ops" ]] && { cat "$t.ops" > "$t"; rm -f "$t.ops"; }
echo "trial copy $(shasum -a 256 < "$t" | cut -c1-16) of base $(cat "$t.base")"
(cd "$p" && "$B" "$M/measure.ts" "$t") > "$2/$a-guard-trial.txt" 2>&1; grep -E "silhouette:|validate:|sweep:" "$2/$a-guard-trial.txt" | cut -c1-200
zsh "$A/run.sh" "$D/exact.ts" "$t" > "$2/$a-exact-trial.txt" 2>&1; tail -1 "$2/$a-exact-trial.txt"
(cd "$T" && "$B" "$M/gate.ts" "$t" --soft) > "$2/$a-gate-trial.txt" 2>&1; grep -E "HARD|hard findings" "$2/$a-gate-trial.txt" | cut -c1-260
(cd "$p" && "$B" "$U/🧰️fable-print-refit/measure-file.ts" "$t" 50,100,200,500) > "$2/$a-poses-trial.txt" 2>&1; echo "poses trial: exit $?, PASS $(grep -c " PASS$" "$2/$a-poses-trial.txt"), FAIL $(grep -c " FAIL$" "$2/$a-poses-trial.txt")"
(cd "$p" && "$B" "$U/🧰️fable-balance-b/scan.ts" "$t" pull-walk 9 fine near 481; "$B" "$U/🧰️fable-balance-b/audit.ts" "$t" pull-walk --on case-wheel-patch --gap case-handle grip-l; "$B" "$1/clearance.ts" "$t" pull-walk | grep heel) > "$2/$a-scan-trial.txt" 2>&1; cut -c1-300 "$2/$a-scan-trial.txt"
(cd "$S" && "$B" "🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --file "$t") > "$2/$a-check-trial.txt" 2>&1; echo "check trial: exit $? $(sed -E "s/\x1b\[[0-9;]*m//g" "$2/$a-check-trial.txt" | grep -m1 -E "^(✓|✗)" | cut -c1-200)"' - "$K" "$G" "$@" 2>&1 | grep -v '^\[capacity\]\|^Run \|^Queued\|^Waiting\|^\[tools\]'
