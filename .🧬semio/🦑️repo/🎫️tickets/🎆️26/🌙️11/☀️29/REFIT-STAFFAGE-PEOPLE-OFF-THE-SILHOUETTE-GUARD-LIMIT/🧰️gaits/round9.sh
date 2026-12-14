#!/bin/zsh
# 9️⃣ One grant, measures only: the residuals on the 9 times of the check for the two people whose excess lies on the first or last time of a clip, and the cost of the balance instants against the check CLI as it is for three assets (a walker, the one with the most instants and the slowest solve): seconds of the check CLI on the catalog file and seconds of the fine grid of `scan.ts`, which solves the same instants.
source "${0:A:h}/env.sh"
for a in e-scooter-rider worker-carrying-box; do zsh "$A/run.sh" "$G/scan.ts" "$(ls "$C"/*/"$a"/🔣️.json)" 9 2>&1 | cut -c1-300; done
for a in "$@"; do
  s=$(date +%s); (cd "$S" && timeout 3000 "$B" "🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --asset "$a" --quiet) 2>&1 | grep -m1 -E '^(✓|✗)' | cut -c1-80; echo "$a check CLI $(( $(date +%s)-s )) s"
  zsh "$A/run.sh" "$G/scan.ts" "$(ls "$C"/*/"$a"/🔣️.json)" fine 2>&1 | tail -1
done
