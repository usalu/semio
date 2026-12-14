#!/bin/zsh
# 🧪️ The checks of trial copies before they are written, inside the grant of its caller: trial.sh <id>:<clip>… hands `$GEN/try/<id>.json` to the tools of lane D (their `try-file.sh`: gate and measure with guard, `validateAsset` and sweep), then runs the residuals of the copy on the grids 9, 17, 33 and fine, the check CLI on the copy and, for a person, the five style renditions in the changed clip at 17 times (`styles.ts` of lane D reads the folder of the people); one summary line per person in `$GEN/trial.txt` (the residual lines of the changed clip, and apart from them those of the clips the copy leaves as they are).
source "${0:A:h}/env.sh"
DG="${A:h}/🗑️generated/D"; mkdir -p "$DG/try" "$GEN/trial"
for spec in "$@"; do
  a="${spec%%:*}"; c="${spec#*:}"; o="$GEN/trial/$a.txt"
  cp "$GEN/try/$a.json" "$DG/try/$a.json"; cp "$GEN/try/$a.base" "$DG/try/$a.base"
  zsh "$D/try-file.sh" "$a" > "$o" 2>&1
  echo "#### residuals" >> "$o"; zsh "$A/run.sh" "$G/scan.ts" "$GEN/try/$a.json" 9 17 33 fine 2>&1 | cut -c1-400 >> "$o"
  echo "#### check CLI" >> "$o"; (cd "$S" && timeout 3000 "$B" "🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --file "$GEN/try/$a.json" --quiet) 2>&1 | cut -c1-600 >> "$o"
  echo "#### styles" >> "$o"; if [[ -d "$C/👤️humans/$a" ]]; then zsh "$A/run.sh" "$D/styles.ts" "$GEN/try/$a.json" 17 "$c" 2>&1 | cut -c1-400 >> "$o"; else echo "not a person: $(ls "$C"/*/"$a"/🎭️styles 2>/dev/null | tr '\n' ' ')" >> "$o"; fi
  echo "$a: gate $(grep -m1 'hard findings' "$DG/try/$a.gate.txt" | cut -c1-40); $(grep -m1 -o 'silhouette: [A-Z]*' "$DG/try/$a.measure.txt"); $(grep -m1 -o 'validate: [0-9]* issues' "$DG/try/$a.measure.txt"); $(grep -m1 -o 'sweep: [0-9]* findings' "$DG/try/$a.measure.txt"); residual lines not clean $(sed -n '/#### residuals/,/#### check/p' "$o" | grep "^$a $c " | grep -c ' [1-9][0-9]*/'), in the clips left as they are $(sed -n '/#### residuals/,/#### check/p' "$o" | grep -v "^$a $c " | grep -c ' [1-9][0-9]*/'); check $(grep -m1 -E '^(✓|✗)' "$o" | cut -c1-60); styles $(sed -n '/#### styles/,$p' "$o" | tail -n +2 | tr '\n' ' ' | cut -c1-300)" | tee -a "$GEN/trial.txt"
done
