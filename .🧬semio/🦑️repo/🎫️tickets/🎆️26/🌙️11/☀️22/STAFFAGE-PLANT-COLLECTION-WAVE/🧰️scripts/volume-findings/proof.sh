#!/usr/bin/env bash
# Usage: proof.sh <plant> [steps]   the full proof chain of one shipped plant, one capacity request per step, results in 🗑️generated/volume-findings/proof/<plant>.<step>.{txt,exit}: validate (whole asset with print and volume rules), check (staffage check CLI), matrix (multiview matrix of the asset, STAFFAGE_LANGUAGE=en), model (model-catalog with SEMIO_STAFFAGE_MODEL_ASSETS=<plant>)
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; K="$HERE/../.."; ROOT="$(cd "$K/../../../../../../.." && pwd)"
S="$ROOT/🎓️teaching/🏛️architecture/🧍️staffage"; P="$K/../../☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"
BUN="$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"
plant="$1"; shift; steps="${*:-validate check matrix model}"; O="$K/🗑️generated/volume-findings/proof"; mkdir -p "$O"
for step in $steps; do
  out="$O/$plant.$step.txt"
  case "$step" in
    validate) (cd "$P" && repo capacity run --memory=1800 -- timeout 3000 "$BUN" r3-validate.ts "vegetation/$plant" --catalog-only --volumes) > "$out" 2>&1 ;;
    check) (cd "$S" && repo capacity run --memory=1500 -- timeout 3000 "$BUN" 🔨️modules/🗂️catalog/🩺️check/🟦️.ts --asset "$plant") > "$out" 2>&1 ;;
    matrix) (cd "$S/🧪️tests/🔭️multiview-coverage" && STAFFAGE_LANGUAGE=en repo capacity run --memory=2400 -- timeout 3600 "$BUN" 📊️matrix.ts --language en --out "$O/$plant.matrix" --jobs 1 --assets "$plant") > "$out" 2>&1 ;;
    model) (cd "$ROOT" && SEMIO_STAFFAGE_MODEL_ASSETS="$plant" repo capacity run --memory=2400 -- timeout 3600 "$BUN" node_modules/vitest/vitest.mjs run --configLoader native --maxWorkers=1 --config "$S/🧪️tests/🎚️config/🟦️.ts" "/🧊️model-catalog/" --testTimeout=3600000 --hookTimeout=3600000) > "$out" 2>&1 ;;
  esac
  echo $? > "$O/$plant.$step.exit"
done
