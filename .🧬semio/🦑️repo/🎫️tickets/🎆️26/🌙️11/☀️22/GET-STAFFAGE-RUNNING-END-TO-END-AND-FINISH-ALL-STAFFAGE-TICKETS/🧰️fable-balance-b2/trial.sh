#!/bin/zsh
# 🧪️ What a trial copy must pass before it lands, inside one capacity grant of 1200 MB: trial.sh <id> <trial file> <clip id> writes to `🗑️generated/fable-balance-b2/` the pose rows of the silhouette guard on the copy (`<id>-poses-trial.txt`, `measure-file.ts` of lane fable-print-refit), the balance of the clip on the grids 9, fine, near and 481 (`<id>-scan-trial.txt`, `scan.ts` of lane fable-balance-b) and the verdict of the check CLI on the copy (`<id>-check-trial.txt`).
K="${0:A:h}"; G="${K:h}/🗑️generated/fable-balance-b2"; mkdir -p "$G"
cd /Users/ueli/Documents/semio && repo capacity run --memory=1200 --language=en -- zsh -c '
source "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/REFIT-STAFFAGE-PEOPLE-OFF-THE-SILHOUETTE-GUARD-LIMIT/🧰️refit-D/env.sh"
(cd "$S/📦️packages/🟦️typescript" && "$B" "$U/🧰️fable-print-refit/measure-file.ts" "$3" 50,100,200,500) > "$1/$2-poses-trial.txt" 2>&1; echo "poses trial: exit $?, PASS $(grep -c " PASS$" "$1/$2-poses-trial.txt"), FAIL $(grep -c " FAIL$" "$1/$2-poses-trial.txt")"
(cd "$S/📦️packages/🟦️typescript" && "$B" "$U/🧰️fable-balance-b/scan.ts" "$3" "$4" 9 fine near 481) > "$1/$2-scan-trial.txt" 2>&1; cat "$1/$2-scan-trial.txt" | cut -c1-300
(cd "$S" && "$B" "🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --file "$3") > "$1/$2-check-trial.txt" 2>&1; echo "check trial: exit $? $(sed -E "s/\x1b\[[0-9;]*m//g" "$1/$2-check-trial.txt" | grep -m1 -E "^(✓|✗)" | cut -c1-200)"' - "$G" "$@" 2>&1 | grep -v '^\[capacity\]\|^Run \|^Queued\|^Waiting\|^\[tools\]'
