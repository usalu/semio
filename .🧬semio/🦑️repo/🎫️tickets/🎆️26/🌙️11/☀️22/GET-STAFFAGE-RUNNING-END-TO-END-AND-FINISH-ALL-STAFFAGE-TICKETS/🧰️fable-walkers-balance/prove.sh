#!/bin/zsh
# 🧪️ Proves the candidates `$KEEP/cand/<id>.json` (run it as a job of worker.sh): prove.sh <asset id>… appends one line per person to `$G/proof/summary.txt`: digests of base and candidate, the check CLI with `--moments gate` and without, `r3-validate.ts --volumes`, and the silhouette guard `measure.ts --poses` of the live file (kept as `<id>.silhouette.before.txt` when the live file is still the base). STEPS chooses steps (gate check validate silhouette).
source "${0:A:h}/env.sh"; cd "$R"
mkdir -p "$G/proof"
steps=" ${STEPS:-gate check validate silhouette} "
sha() { shasum -a 256 < "$1" | cut -c1-16 }
for id in "$@"; do
  f="$KEEP/cand/$id.json"; line="$id base $(sha "$KEEP/base/$id.json") candidate $(sha "$f")"
  [[ "$steps" == *" gate "* ]] && { "$B" "$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --file "$f" --moments gate --no-progress > "$G/proof/$id.gate.txt" 2>&1; line="$line | gate $? ($(grep -c '^✓' "$G/proof/$id.gate.txt") ✓ $(grep -c '^✗' "$G/proof/$id.gate.txt") ✗)" }
  [[ "$steps" == *" check "* ]] && { "$B" "$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --file "$f" --no-progress > "$G/proof/$id.check.txt" 2>&1; line="$line | check $? ($(grep -c '^✓' "$G/proof/$id.check.txt") ✓ $(grep -c '^✗' "$G/proof/$id.check.txt") ✗)" }
  [[ "$steps" == *" validate "* ]] && { (cd "$R3" && "$B" r3-validate.ts --file "$f" --volumes) > "$G/proof/$id.validate.txt" 2>&1; line="$line | validate $?: $(tail -1 "$G/proof/$id.validate.txt" | cut -c1-90)" }
  [[ "$steps" == *" silhouette "* ]] && cmp -s "$C/👤️humans/$id/🔣️.json" "$KEEP/base/$id.json" && { "$B" "$P" --poses $id > "$G/proof/$id.silhouette.before.txt" 2>&1; line="$line | silhouette before $?: $(grep -c 'PASS$' "$G/proof/$id.silhouette.before.txt") PASS $(grep -c 'FAIL$' "$G/proof/$id.silhouette.before.txt") FAIL" }
  echo "$line" | tee -a "$G/proof/summary.txt"
done
