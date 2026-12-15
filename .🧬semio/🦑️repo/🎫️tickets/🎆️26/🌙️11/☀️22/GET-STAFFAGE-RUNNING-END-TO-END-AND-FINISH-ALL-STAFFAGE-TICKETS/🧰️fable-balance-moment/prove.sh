#!/bin/zsh
# 🧪️ The proofs of landed assets, one asset after the other inside the worker grant: prove.sh <asset id>… appends one line per asset to ../🗑️generated/fable-balance-moment/proof/summary.txt: digest, the check CLI with `--moments gate`, the plain check, `r3-validate.ts --volumes`, the silhouette guard `measure.ts --poses` (STEPS="gate check validate silhouette" by default), and what changed against the last commit (untouched.py).
source "${0:A:h}/env.sh"; cd "$R"
mkdir -p "$G/proof"
steps=" ${STEPS:-gate check validate silhouette} "
for id in "$@"; do
  f=$(ls "$C"/*/$id/🔣️.json); line="$id $(shasum -a 256 < "$f" | cut -c1-16)"
  [[ "$steps" == *" gate "* ]] && { "$B" "$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --asset $id --moments gate --no-progress > "$G/proof/$id.gate.txt" 2>&1; line="$line | gate $? ($(grep -c '^✓' "$G/proof/$id.gate.txt") ✓ $(grep -c '^✗' "$G/proof/$id.gate.txt") ✗)" }
  [[ "$steps" == *" check "* ]] && { "$B" "$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --asset $id --no-progress > "$G/proof/$id.check.txt" 2>&1; line="$line | check $? ($(grep -c '^✓' "$G/proof/$id.check.txt") ✓ $(grep -c '^✗' "$G/proof/$id.check.txt") ✗)" }
  [[ "$steps" == *" validate "* ]] && { (cd "$R3" && "$B" r3-validate.ts --file "$f" --volumes) > "$G/proof/$id.validate.txt" 2>&1; line="$line | validate $?: $(tail -1 "$G/proof/$id.validate.txt" | cut -c1-90)" }
  [[ "$steps" == *" silhouette "* ]] && { "$B" "$P" --poses $id > "$G/proof/$id.silhouette.txt" 2>&1; line="$line | silhouette $?: $(tail -1 "$G/proof/$id.silhouette.txt" | cut -c1-90)" }
  line="$line | $(python3 "$L/untouched.py" $id | head -1 | sed 's/^[^;]*; //')"
  echo "$line" | tee -a "$G/proof/summary.txt"
done
