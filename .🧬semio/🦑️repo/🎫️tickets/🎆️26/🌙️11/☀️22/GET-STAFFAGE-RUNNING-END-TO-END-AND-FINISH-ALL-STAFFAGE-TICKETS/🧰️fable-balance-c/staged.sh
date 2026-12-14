#!/bin/zsh
# 🧪️ Runs tools of this folder against the staged catalog copy under one capacity grant: staged.sh <megabytes> "<tool> <args…>"… (one quoted argument per run; `@<asset id>` becomes that asset's document in the staged catalog, `check <asset id>` runs the check CLI with `--catalog <staged root>`)
R=/Users/ueli/Documents/semio
L="${0:A:h}"
C="${L:h}/🗑️generated/fable-balance-c/catalog"
cd "$R" || exit 1
if [[ "$1" != --inside ]]; then
  mb="$1"; shift
  repo capacity run --memory="$mb" --language=en -- zsh "$L/staged.sh" --inside "$@" 2>&1 | grep -v '^Run 2026\|^\[capacity\]\|^\[tools\]\|^Waiting\|^Queued'
  exit
fi
shift
for job in "$@"; do
  parts=(${=job})
  if [[ "${parts[1]}" == check ]]; then
    repo tools exec bun -- "🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --catalog "$C" --asset "${parts[2]}"
    continue
  fi
  args=()
  for a in "${(@)parts[2,-1]}"; do
    if [[ "$a" == @* ]]; then args+=("$C"/*/"${a#@}"/🔣️.json); else args+=("$a"); fi
  done
  if [[ "${parts[1]}" == *.py ]]; then python3 "$L/${parts[1]}" "${args[@]}"; else repo tools exec bun -- "$L/${parts[1]}" "${args[@]}"; fi
done
