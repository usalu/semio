#!/bin/zsh
# 🐄️ Lands the re-timed four-footed walks (duty factor 0.78: three or four feet always carry) in the live catalog, one asset after the other inside the worker grant: walks.sh [<asset>:<clip>…]; per asset the digest before, the re-timing (written only when the rule and validateAsset are clean and the file did not change meanwhile), the texts, the planted-foot travel, and the gate.
source "${0:A:h}/env.sh"; cd "$R"
(( $# )) || set -- dairy-cow:walk-cycle horse:walk-cycle goat:walk-cycle pig:walk-cycle sheep:walk-cycle roe-deer:walk-cycle labrador-dog:walk-cycle domestic-cat:walk-cycle hedgehog:forage-walk
for a in "$@"; do
  id=${a%%:*}; clip=${a##*:}; f="$C/🐕️animals/$id/🔣️.json"
  echo "== $id $clip before $(shasum -a 256 < "$f" | cut -c1-16)"
  "$B" "$L/retime.ts" --asset $id --clip $clip --duty 0.78 --write 2>&1 | grep -v "^limb" | cut -c1-300
  python3 "$L/describe.py" $id
  "$B" "$L/slide.ts" --clip $clip $id
  "$B" "$L/gate.ts" $id
  echo "   after $(shasum -a 256 < "$f" | cut -c1-16)"
done
