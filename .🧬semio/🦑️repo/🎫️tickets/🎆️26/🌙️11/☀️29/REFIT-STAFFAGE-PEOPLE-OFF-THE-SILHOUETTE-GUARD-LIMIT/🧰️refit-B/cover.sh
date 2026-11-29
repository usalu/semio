#!/bin/zsh
# 🧮️ `cover.ts` for the located shapes and solids of people (the `COVER` line of `plan.py` over the cluster files of a label), inside the grant of its caller: cover.sh <label> <share> <id>… writes `$GEN/cover-<label>/<id>.txt`. The label `try` reads `$GEN/try/guard-<id>.txt` and looks at the trial copy.
source "${0:A:h}/env.sh"
l="$1"; sh="$2"; shift 2; mkdir -p "$GEN/cover-$l"
for a in "$@"; do
  folder="$GEN/where-$l"; src="$a"; [[ "$l" == try ]] && { folder="$GEN/try"; src="$GEN/try/$a.json"; }
  specs="$(python3 "$FB/plan.py" "$folder" "$a" "$sh" | grep '^COVER ' | cut -c7-)"
  [[ -n "$specs" ]] || { echo "nothing located" > "$GEN/cover-$l/$a.txt"; continue; }
  zsh "$FB/run.sh" cover.ts "$src" ${=specs} > "$GEN/cover-$l/$a.txt" 2>&1
done
