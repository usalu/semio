#!/bin/zsh
# 🔬️ The checks of a trial copy without a new refit: check.sh <id> prints guard, `validateAsset` and sweep (`MR/measure.ts`) and the verdict of the check CLI of `$GEN/try/<id>.json`.
source "${0:A:h}/env.sh"
(cd "$S/📦️packages/🟦️typescript" && timeout 600 "$B" "$M/measure.ts" "$GEN/try/$1.json") 2>&1 | grep -E "silhouette:|validate:|sweep:|^   " | cut -c1-260
(cd "$S" && timeout 600 "$B" "🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --file "$GEN/try/$1.json") 2>&1 | grep -E "^(✓|✗)|UNSUITABLE|suitability" | cut -c1-200
