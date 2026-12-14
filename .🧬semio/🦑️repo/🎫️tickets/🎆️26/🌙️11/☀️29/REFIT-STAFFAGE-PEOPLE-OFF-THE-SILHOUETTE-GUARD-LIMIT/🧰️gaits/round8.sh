#!/bin/zsh
# 8️⃣ One grant: the nurse's keyer with her 96 keys and the checks of her trial copy, then the write and the proof (`land.sh`) of every person whose last line in `$GEN/trial.txt` is clean in all of gate, guard, `validateAsset`, sweep, residuals, check CLI and styles; the others are named and not written.
source "${0:A:h}/env.sh"
zsh "$G/round5.sh" nurse-walking | grep -v "^  \(heel\|ball\|shank\|thigh\|foot\|toe\)-" | cut -c1-330
zsh "$G/trial.sh" nurse-walking:brisk-walk
ok=()
for a in "$@"; do
  line="$(grep "^$a: " "$GEN/trial.txt" | tail -1)"
  if [[ "$line" == *"hard findings: 0"*"silhouette: OK"*"validate: 0 issues"*"sweep: 0 findings"*"residual lines not clean 0"*"check ✓"* ]] && [[ "$line" != *" problems"* || "$(echo "$line" | grep -o '[0-9]* problems' | sort -u)" == "0 problems" ]] && [[ "$line" != *"rendition issues"* || "$(echo "$line" | grep -o '[0-9]* rendition issues' | sort -u)" == "0 rendition issues" ]]; then ok+=("$a"); else echo "NOT WRITTEN $a: $line" | cut -c1-600; fi
done
echo "to write: $ok"
zsh "$G/land.sh" $ok
