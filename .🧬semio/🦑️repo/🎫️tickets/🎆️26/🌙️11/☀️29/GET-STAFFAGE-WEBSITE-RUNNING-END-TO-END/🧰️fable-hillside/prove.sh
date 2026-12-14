#!/bin/sh
# ✅️ Runs one proof stage of the hillside-badminton-house candidate and logs it to the lane scratch folder: `prove.sh proof` (measures the thermal region areas, regenerates the document from them, then the full proof with volume rules), `prove.sh fast` (schema and asset rules), `prove.sh check` (check CLI), `prove.sh catalog` (the published catalog file as it is), `prove.sh publish`, `prove.sh compare` (pixel comparison of every drawing of the candidate with the published file in en and de, to run before publishing), `prove.sh all` (proof, check and compare in a row). The last line of each log is `exit <code>`.
K="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY"
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
S="/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage"
G="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/GET-STAFFAGE-WEBSITE-RUNNING-END-TO-END/🗑️generated/fable-hillside"
BUN=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
C="$K/assets/hillside-badminton-house/🔣️.json"
mkdir -p "$G"
case "$1" in
  proof) cd "$K/assets/hillside-badminton-house" && "$BUN" measure-hillside-badminton-house.ts 50 thermal-coverage 2> "$G/measure.err" | python3 areas-hillside-badminton-house.py > "$G/areas.log" 2>&1 && python3 author-hillside-badminton-house.py > /dev/null || { echo "exit 1" > "$G/proof.log"; exit 1; }
    cd "$T" && "$BUN" r3-validate.ts --file "$C" --volumes > "$G/proof.log" 2>&1; echo "exit $?" >> "$G/proof.log" ;;
  fast) cd "$T" && "$BUN" r3-validate.ts --file "$C" --no-print > "$G/fast.log" 2>&1; echo "exit $?" >> "$G/fast.log" ;;
  check) "$BUN" "$S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --file "$C" > "$G/check.log" 2>&1; echo "exit $?" >> "$G/check.log" ;;
  catalog) cd "$T" && "$BUN" r3-validate.ts houses/hillside-badminton-house --catalog-only > "$G/catalog.log" 2>&1; echo "exit $?" >> "$G/catalog.log" ;;
  publish) cd "$K" && "$BUN" publish.ts hillside-badminton-house > "$G/publish.log" 2>&1; echo "exit $?" >> "$G/publish.log" ;;
  compare) cd "$(dirname "$0")" || exit 1
    for l in en de; do "$BUN" compare.ts "$C" "$S/🗂️catalog/🏠️houses/hillside-badminton-house/🔣️.json" "$G/compare" $l 50,100,200,500 > "$G/compare-$l.log" 2>&1; echo "exit $?" >> "$G/compare-$l.log"; done ;;
  all) for stage in proof check compare; do "$0" $stage; done ;;
  *) echo "usage: prove.sh proof|fast|check|catalog|publish|compare|all"; exit 2 ;;
esac
