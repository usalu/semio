#!/bin/zsh
# 🧪️ Lands and proves assets inside the worker grant: prove.sh <asset id>… For each asset the candidate ../🗑️generated/fable-balance-moment-2/landed/<id>.json is compared with the live file and written again when the live file differs (the replica can revert a file); then the check CLI with `--moments gate`, the plain check, `r3-validate.ts --volumes` and the silhouette guard `measure.ts --poses` run, the silhouette rows are compared with the rows of the file before the change (sil0/<id>.txt), the digest is compared once more, and one line per asset goes to proof/summary.txt.
source "${0:A:h}/env.sh"; cd "$R"
mkdir -p "$G/proof"
for id in "$@"; do
  f=$(ls "$C"/*/$id/🔣️.json); c="$G/landed/$id.json"
  [[ -f "$c" ]] || { echo "$id: no candidate"; continue }
  relanded=0
  cmp -s "$f" "$c" || { cp "$c" "$f"; relanded=1 }
  line="$id $(shasum -a 256 < "$c" | cut -c1-16) written $relanded"
  "$B" "$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --asset $id --moments gate --no-progress > "$G/proof/$id.gate.txt" 2>&1; line="$line | gate $? ($(grep -c '^✓' "$G/proof/$id.gate.txt") ✓ $(grep -c '^✗' "$G/proof/$id.gate.txt") ✗)"
  "$B" "$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --asset $id --no-progress > "$G/proof/$id.check.txt" 2>&1; line="$line | check $? ($(grep -c '^✓' "$G/proof/$id.check.txt") ✓ $(grep -c '^✗' "$G/proof/$id.check.txt") ✗)"
  (cd "$R3" && "$B" r3-validate.ts --file "$f" --volumes) > "$G/proof/$id.validate.txt" 2>&1; line="$line | validate $?: $(tail -1 "$G/proof/$id.validate.txt" | cut -c1-80)"
  "$B" "$P" --poses $id > "$G/proof/$id.silhouette.txt" 2>&1
  line="$line | silhouette: $(python3 "$L/rows.py" "$G/sil0/$id.txt" "$G/proof/$id.silhouette.txt")"
  cmp -s "$f" "$c" && line="$line | live = candidate" || line="$line | LIVE DIFFERS"
  echo "$line" | tee -a "$G/proof/summary.txt"
done
