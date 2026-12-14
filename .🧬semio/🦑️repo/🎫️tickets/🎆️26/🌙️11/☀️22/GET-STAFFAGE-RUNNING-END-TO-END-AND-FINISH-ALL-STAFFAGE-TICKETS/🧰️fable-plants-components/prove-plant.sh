#!/usr/bin/env bash
# Usage: prove-plant.sh <plant>...   proves the landing file landing/🌳️vegetation/<plant>/🔣️.json as a file, never through the live catalog (the sync may set a catalog file back at any time): IoU measure in the default pose (POSES=--every-pose: every pose that is no key pose), check CLI (--file), silhouette and three-views guard, one render per scale with a sheet, then whole-asset validation with every measured volume rule; the plants one after the other under one capacity request (MEMORY in MB, default 1500; STEPS="measure check guard look validate" picks steps); output 🗑️generated/fable-plants-components/proof/<plant>.{measure,check,guard,validate}.txt and look/, one line per plant in proof/summary.txt
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; T="$(cd "$HERE/.." && pwd)"; ROOT="$(cd "$T/../../../../../../.." && pwd)"
S="$ROOT/🎓️teaching/🏛️architecture/🧍️staffage"; BUN="$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"
PW="$T/../STAFFAGE-PLANT-COLLECTION-WAVE/🧰️scripts/volume-cure"; R3="$ROOT/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
G="$T/🗑️generated/fable-plants-components"; O="$G/proof"; mkdir -p "$O" "$G/look"
if [ "${INSIDE:-}" != 1 ]; then INSIDE=1 exec repo capacity run --memory="${MEMORY:-1500}" --language=en -- "$0" "$@"; fi
for plant in "$@"; do file="$HERE/landing/🌳️vegetation/$plant/🔣️.json"; started=$(date +%s); steps=" ${STEPS:-measure check guard look validate} "; line="$plant"
case "$steps" in *" measure "*) timeout 3000 "$BUN" "$HERE/measure.ts" ${POSES:---default-pose} "$file" > "$O/$plant.measure.txt" 2>&1; line="$line measure $? ($(grep -c 'PASS$' "$O/$plant.measure.txt") PASS $(grep -c 'FAIL$' "$O/$plant.measure.txt") FAIL)" ;; esac
case "$steps" in *" check "*) (cd "$S" && timeout 3000 "$BUN" 🔨️modules/🗂️catalog/🩺️check/🟦️.ts --file "$file") > "$O/$plant.check.txt" 2>&1; line="$line check $? ($(grep -c '✓' "$O/$plant.check.txt") ✓ $(grep -c '✗' "$O/$plant.check.txt") ✗)" ;; esac
case "$steps" in *" guard "*) timeout 3000 "$BUN" "$PW/guard.ts" "$file" > "$O/$plant.guard.txt" 2>&1; line="$line guard $?" ;; esac
case "$steps" in *" look "*) for s in 50 100 200 500; do timeout 900 "$BUN" "$PW/draw.ts" --file "$file" "$s" "$G/look/$plant.landing.s$s.png" > /dev/null 2>&1; done; python3 "$PW/sheet.py" "$G/look" landing "$plant" > /dev/null 2>&1 ;; esac
case "$steps" in *" validate "*) (cd "$R3" && timeout 3400 "$BUN" r3-validate.ts --file "$file" --volumes) > "$O/$plant.validate.txt" 2>&1; line="$line validate $?: $(tail -1 "$O/$plant.validate.txt" | cut -c1-140)" ;; esac
echo "$line | seconds $(( $(date +%s) - started )) $(shasum -a 256 "$file" | cut -c1-16) $(wc -c < "$file") B" | tee -a "$O/summary.txt"
done
