#!/bin/zsh
# 🎲️ Runs every seed of both dependency laws on its own, one process at a time. Usage: seeds-long.sh <program> <out dir> <from> <to>. Failures: <out dir>/failed.txt with one log per failing seed.
program=$1; out=$2
export RUST_MIN_STACK=67108864 SEMIO_BUILD_MODE=prototype SEMIO_LANGUAGE=en SEMIO_WORKSPACE_ROOT=/Users/ueli/Documents/semio XLSX_SEED_COUNT=1
cd "/Users/ueli/.l/3f08/xlsx-next/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/📦️packages/🦀️rust" || exit 1
mkdir -p "$out"
for seed in {$3..$4}; do
  for law in recalculating_after_structural_edits recalculating_through_the_index; do
    log="$out/$law-$seed.log"
    XLSX_SEED_FIRST=$seed "$program" ${law}_equals_calculating_the_whole_workbook_1_of_4 --nocapture > "$log" 2>&1 && rm "$log" || echo "$law $seed $(grep -a -A2 panicked "$log" | sed -n 2,3p | tr '\n' ' ' | cut -c1-200)" >> "$out/failed.txt"
  done
  echo $seed > "$out/done.txt"
done
