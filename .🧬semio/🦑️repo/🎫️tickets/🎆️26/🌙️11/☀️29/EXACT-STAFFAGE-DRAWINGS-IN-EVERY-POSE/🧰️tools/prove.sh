#!/bin/zsh
# 🩺️ Write and full proof of one asset, one process after the other inside the grant of its caller (the chain of the finishing lane with the guard in every pose). It refuses unless `$GEN/light/<id>.txt` ends in PASS for the very trial copy `$GEN/try/<id>.json` and the catalog file still is the one the copy was made from (`$GEN/try/<id>.base`, the first 16 digits of its sha-256). Then it copies the trial copy over the catalog file and writes one line per check into `$GEN/proof/<id>.txt`: the gate over every subject (`MR/gate.ts --soft`), the official scan, guard, `validateAsset` and three-views sweep (`MR/measure.ts`), the check CLI, every body shape on a lattice and the guard in every pose, the matrix of the asset to its end and the single-asset run of `🧊️model-catalog`. With a second argument only that part runs, so each part asks the queue for what it needs: `write` (the write, gate, scan, guard, check CLI, lattice, poses), `matrix`, `modelcat`. prove.sh <id> [write|matrix|modelcat]
source "${0:A:h}/env.sh"
a="$1"; part="${2:-all}"; d="$GEN/proof"; mkdir -p "$d"; o="$d/$a.txt"; f="$(ls "$C"/*/"$a"/🔣️.json)"
cd "$T"
if [[ $part == all || $part == write ]]; then
grep -q "LIGHT PROOF $a: PASS" "$GEN/light/$a.txt" && grep -q "copy sha-256 $(shasum -a 256 < "$GEN/try/$a.json" | cut -c1-16)" "$GEN/light/$a.txt" || { echo "$a: no passed light proof of this trial copy, nothing written"; exit 1; }
now="$(shasum -a 256 < "$f" | cut -c1-16)"
if [[ "$now" != "$(shasum -a 256 < "$GEN/try/$a.json" | cut -c1-16)" ]]; then
  [[ "$now" == "$(cat "$GEN/try/$a.base")" ]] || { echo "$a: the catalog file changed since the trial copy was made, nothing written"; exit 1; }
  cat "$GEN/try/$a.json" > "$f"
fi
echo "proof of $(date +%F\ %H:%M), written $now -> $(shasum -a 256 < "$f" | cut -c1-16)" > "$o"
timeout 3000 "$B" "$M/gate.ts" "$a" --soft > "$d/$a-gate.log" 2>&1; echo "gate exit $? $(tail -1 "$d/$a-gate.log" | cut -c1-200)" >> "$o"
timeout 3000 "$B" 🔎️scan.ts --language en "$a" > "$d/$a-scan.log" 2>&1; echo "scan exit $? $(tail -1 "$d/$a-scan.log" | cut -c1-200)" >> "$o"
(cd "$S/📦️packages/🟦️typescript" && timeout 3000 "$B" "$M/measure.ts" "$a") > "$d/$a-measure.log" 2>&1; echo "measure exit $?" >> "$o"; grep -E "silhouette:|validate:|sweep:|bbox" "$d/$a-measure.log" | cut -c1-300 >> "$o"
(cd "$S" && timeout 3000 "$B" "🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --asset "$a") > "$d/$a-check.log" 2>&1; echo "check: exit $? $(grep -m1 -E '^(✓|✗)' "$d/$a-check.log" | cut -c1-160)" >> "$o"
for s in 500 200 100 50; do timeout 2400 zsh "$X/run.sh" exact.ts "$a" --scales $s; done 2>&1 | grep -E "EXACT|rror" >> "$o"
for s in 500 200 100 50; do timeout 2400 zsh "$X/run.sh" "$F/poses.ts" "$a" --scales $s; done 2>&1 | grep -E "POSES|!|rror" >> "$o"
fi
if [[ $part == all || $part == matrix ]]; then
rm -rf "$GEN/matrix-$a"; s=$(date +%s); timeout ${MATRIX_TIMEOUT:-7200} "$B" 📊️matrix.ts --language en --out "$GEN/matrix-$a" --jobs 1 --fresh --assets "$a" > "$d/$a-matrix.log" 2>&1
echo "matrix exit $? $(grep '\[matrix\].*cells:' "$d/$a-matrix.log" | tail -1 | cut -c1-300) ($(( $(date +%s)-s )) s) $(python3 "$M/cells.py" "$GEN/matrix-$a" 2>&1 | tail -3 | tr '\n' ' ' | cut -c1-600)" >> "$o"
fi
if [[ $part == all || $part == modelcat ]]; then
s=$(date +%s); (cd "$R" && SEMIO_STAFFAGE_MODEL_ASSETS="$a" timeout 3600 "$B" node_modules/vitest/vitest.mjs run --configLoader native --maxWorkers=1 --config "$S/🧪️tests/🎚️config/🟦️.ts" /🧊️model-catalog/ --testTimeout=3600000 --hookTimeout=3600000) > "$d/$a-modelcat.log" 2>&1; r=$?
echo "model-catalog exit $r ($(( $(date +%s)-s )) s): $(grep -E 'Tests ' "$d/$a-modelcat.log" | tail -1 | sed -E 's/\x1b\[[0-9;]*m//g' | tr -s ' ')" >> "$o"
sed -E 's/\x1b\[[0-9;]*m//g' "$d/$a-modelcat.log" | grep -E '^[[:space:]]*\+[[:space:]]+"' | sed -E 's/^[[:space:]]*\+[[:space:]]+//' | sort -u | cut -c1-240 >> "$o"
fi
echo "sha-256 $(shasum -a 256 < "$f" | cut -c1-16), $(wc -c < "$f" | tr -d ' ') bytes; done $(date +%H:%M)" >> "$o"
