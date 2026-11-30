#!/bin/zsh
# 🏁️ The write of refitted people inside the grant of its caller, one after the other: per id the trial copy anew from the catalog file of this moment (`outline.sh`, `people/<id>.ts --out`), its light proof (`light.sh`: guard, `validateAsset`, sweep, check CLI on the copy), the multiview gate of every subject on the copy (`MR/gate.ts --soft`, no hard finding), the margin rule of this lane on that proof (no distance check above 75 % of its limit; `margins.py` reads the distances rounded to 0.1 mm, so its share is 0.7545, between 11.25 and the next possible 11.41 mm), and only then the write with the first part of the proof (`prove.sh <id> write`: gate, scan, guard, check CLI on the catalog file). A person whose catalog file already is what the recipe makes, with its write proof on file, is left alone. final.sh <id>…
source "${0:A:h}/env.sh"
mkdir -p "$GEN/try" "$GEN/final"
for a in "$@"; do
  f="$(ls "$C"/*/"$a"/🔣️.json)"; shasum -a 256 < "$f" | cut -c1-16 > "$GEN/try/$a.base"; rm -f "$GEN/try/$a.json"
  zsh "$FB/outline.sh" "$a" > "$GEN/try/$a.outline.txt" 2>&1
  zsh "$FB/run.sh" refit.ts "$a" --out "$GEN/try/$a.json" > "$GEN/try/$a.tool.txt" 2>&1
  [[ -s "$GEN/try/$a.json" ]] || { echo "$a: no trial copy: $(tail -2 "$GEN/try/$a.tool.txt")"; continue; }
  [[ -s "$GEN/proof/$a.txt" && "$(shasum -a 256 < "$f" | cut -c1-16)" == "$(shasum -a 256 < "$GEN/try/$a.json" | cut -c1-16)" ]] && grep -q "^check: exit 0" "$GEN/proof/$a.txt" && { echo "$a: landed already, the catalog file is what the recipe makes"; continue; }
  zsh "$FB/light.sh" "$a" | grep -q PASS || { echo "$a: light proof failed"; continue; }
  (cd "$T" && timeout 900 "$B" "$M/gate.ts" "$GEN/try/$a.json" --soft) > "$GEN/light/$a-gate.log" 2>&1 || { echo "$a: the multiview gate of the trial copy has hard findings: $(grep HARD "$GEN/light/$a-gate.log" | head -3 | cut -c1-200 | tr '\n' '|')"; continue; }
  t="$GEN/final/$a"; rm -rf "$t"; mkdir -p "$t"; grep -E " 1:[0-9]+ bbox " "$GEN/light/$a.txt" > "$t/guard-$a.txt"; echo "three-views sweep" >> "$t/guard-$a.txt"
  python3 "$F/margins.py" "$t" 0.7545 | tail -n +2 | grep -q " distance " && { echo "$a: a distance check is above 75 %: $(python3 "$F/margins.py" "$t" 0.7545 | tail -1)"; continue; }
  zsh "$FB/prove.sh" "$a" write; echo "$a: written, $(grep -cE 'exit 0' "$GEN/proof/$a.txt") of 4 parts exit 0"
done
