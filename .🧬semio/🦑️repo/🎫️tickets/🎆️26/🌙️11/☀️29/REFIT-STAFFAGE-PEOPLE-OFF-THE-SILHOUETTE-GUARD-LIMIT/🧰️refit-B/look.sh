#!/bin/zsh
# 🔭️ `look.ts` of people inside the grant of its caller, one process per person: look.sh <label> <id>… writes `$GEN/<label>/guard-<id>.txt` (readable by `margins.py`) and pictures into `$GEN/<label>/png`, and the multiview gate of every subject (`MR/gate.ts --soft`) into `$GEN/<label>/gate-<id>.txt`. With the label `try` each person is first redrawn by `people/<id>.ts --out $GEN/try/<id>.json` from the catalog file of this moment (its digest goes to `$GEN/try/<id>.base`) and the copy is looked at.
source "${0:A:h}/env.sh"
l="$1"; shift; d="$GEN/$l"; mkdir -p "$d"
for a in "$@"; do
  src="$a"
  if [[ "$l" == try ]]; then
    f="$(ls "$C"/*/"$a"/🔣️.json)"; shasum -a 256 < "$f" | cut -c1-16 > "$d/$a.base"; rm -f "$d/$a.json"
    zsh "$FB/outline.sh" "$a" > "$d/$a.outline.txt" 2>&1
    zsh "$FB/run.sh" refit.ts "$a" --out "$d/$a.json" > "$d/$a.tool.txt" 2>&1
    [[ -s "$d/$a.json" ]] || { echo "$a: no trial copy: $(tail -2 "$d/$a.tool.txt")"; continue; }
    src="$d/$a.json"
  fi
  (cd "$S/📦️packages/🟦️typescript" && timeout 1500 "$B" "$FB/look.ts" "$src" 0.75 "$d/png") > "$d/guard-$a.txt" 2>&1
  (cd "$T" && timeout 900 "$B" "$M/gate.ts" "$src" --soft) > "$d/gate-$a.txt" 2>&1; echo "$a gate: exit $? $(grep -E 'HARD' "$d/gate-$a.txt" | cut -c1-160 | tr '\n' '|')" >> "$d/guard-$a.txt"
  echo "$a: $(grep -E 'silhouette:|validate:|sweep:|tight:| gate:' "$d/guard-$a.txt" | cut -d' ' -f2- | tr '\n' ';')"
done
